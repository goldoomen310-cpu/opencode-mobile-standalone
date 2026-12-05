'use strict';
/*
 * Generic live-dump Frida script (used with the Gadget-repacked clone of an
 * offline/single-player target, or with frida-server on debuggable/root
 * targets). Defensive by design: every hook is individually wrapped so a
 * missing API/symbol can never crash the target process.
 *
 * RPC surface (call from frida client / agent):
 *   rpc.exports.loadedModules()  -> [{name,path,base,size}]
 *   rpc.exports.hookLuaBuffers() -> count of hooked load routines
 *   rpc.exports.ping()           -> "pong"
 */

function log() {
  const args = Array.prototype.slice.call(arguments);
  console.log.apply(console, ['[live-dump]'].concat(args));
}

function loadedModules() {
  return Process.enumerateModules().map(function (m) {
    return { name: m.name, path: m.path, base: m.base.toString(), size: m.size };
  });
}

function findExport(moduleName, symbol) {
  try {
    return Module.findExportByName(moduleName, symbol);
  } catch (e) {
    return null;
  }
}

function hookLuaBuffers() {
  let hooked = 0;
  const candidates = [
    // (const char* buff, size_t len, ...) style routines across Lua/Luau builds.
    // Argument layout differs per build; we probe the common (buff,len) pair
    // and only copy when the length looks sane.
    'luaL_loadbuffer',
    'luaL_loadbufferx',
    'lua_load',
    'luau_load',
  ];
  const modules = Process.enumerateModules();
  for (let i = 0; i < modules.length; i++) {
    const mod = modules[i];
    for (let j = 0; j < candidates.length; j++) {
      const symbol = candidates[j];
      const addr = findExport(mod.name, symbol);
      if (addr === null) continue;
      try {
        Interceptor.attach(addr, {
          onEnter: function (args) {
            try {
              const len = args[1].toInt32();
              if (len <= 0 || len > 64 * 1024 * 1024) return;
              const data = Memory.readByteArray(args[0], len);
              send({ type: 'lua-buffer', symbol: symbol, length: len }, data);
            } catch (e) {
              log('lua hook read failed:', String(e));
            }
          },
        });
        hooked++;
        log('hooked', mod.name, symbol);
      } catch (e) {
        log('hook failed', mod.name, symbol, String(e));
      }
    }
  }
  return hooked;
}

function enumerateJavaLoaders() {
  if (typeof Java === 'undefined' || Java === null) return;
  try {
    const loaders = [];
    Java.enumerateClassLoaders({
      onMatch: function (loader) {
        try {
          loaders.push(String(loader.getClass().getName()));
        } catch (e) { /* ignore */ }
      },
      onComplete: function () {
        log('classloaders(' + loaders.length + '):', loaders.join(', '));
      },
    });
  } catch (e) {
    log('classloader enumeration unavailable:', String(e));
  }
}

rpc.exports = {
  ping: function () { return 'pong'; },
  loadedModules: loadedModules,
  hookLuaBuffers: hookLuaBuffers,
};

setImmediate(function () {
  try {
    const mods = loadedModules();
    log('process:', Process.id, 'modules:', mods.length);
    Java.perform(function () { enumerateJavaLoaders(); });
  } catch (e) {
    log('init failed:', String(e));
  }
});
