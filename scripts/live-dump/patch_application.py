#!/usr/bin/env python3
"""Insert System.loadLibrary("frida-gadget") into a decoded app's Application.

Usage: patch_application.py <decoded-dir>

Works on apktool output. Finds the android:name of <application> in
AndroidManifest.xml (or synthesizes a tiny Application subclass when the
app declares none), locates its smali file across smali* dirs, and either
patches onCreate() (bumping .locals so v0 is a safe scratch register) or
adds a fresh onCreate() that calls super + loadLibrary. Idempotent.
"""
import glob
import os
import re
import sys


def app_package_and_name(manifest_path):
    text = open(manifest_path, encoding="utf-8").read()
    pkg = re.search(r'\bpackage="([^"]+)"', text)
    package = pkg.group(1) if pkg else ""
    m = re.search(r'<application\b[^>]*\bandroid:name="([^"]+)"', text, re.S)
    return text, package, (m.group(1) if m else None)


def fqcn_of(package, name):
    if name.startswith("."):
        return package + name
    if "." not in name:
        return f"{package}.{name}"
    return name


def find_smali(decoded, fqcn):
    rel = fqcn.replace(".", "/") + ".smali"
    for candidate in sorted(glob.glob(os.path.join(decoded, "smali*", rel))):
        return candidate
    hits = sorted(glob.glob(os.path.join(decoded, "smali*", "**", os.path.basename(rel)), recursive=True))
    return hits[0] if hits else None


def patch_smali(path):
    text = open(path, encoding="utf-8").read()
    if "frida-gadget" in text:
        print(f"already patched: {path}")
        return
    load_snippet = (
        '    const-string v0, "frida-gadget"\n'
        "    invoke-static {v0}, Ljava/lang/System;->loadLibrary(Ljava/lang/String;)V\n"
    )
    # Case 1: existing onCreate()V -> bump .locals by 1 (frees v0 as scratch,
    # shifts params up by one register, which smali handles automatically).
    m = re.search(r"(\.method[^\n]*\bonCreate\(\)V[^\n]*\n(?:[^\n]*\n)*?\s*\.locals\s+)(\d+)", text)
    if m:
        old_locals = int(m.group(2))
        patched = text[: m.start(2)] + str(old_locals + 1) + text[m.end(2):]
        # Re-locate insertion point after the .locals line in the patched text.
        m2 = re.search(r"\.method[^\n]*\bonCreate\(\)V[^\n]*\n(?:[^\n]*\n)*?\s*\.locals\s+\d+[^\n]*\n", patched)
        patched = patched[: m2.end()] + load_snippet + patched[m2.end():]
        open(path, "w", encoding="utf-8").write(patched)
        print(f"patched onCreate in {path}")
        return
    # Case 2: synthesize onCreate() calling the direct superclass.
    sup = re.search(r"^\.super\s+(\S+)", text, re.M)
    super_class = sup.group(1) if sup else "Landroid/app/Application;"
    method = (
        "\n.method public onCreate()V\n"
        "    .locals 1\n"
        f"    invoke-super {{p0}}, {super_class}->onCreate()V\n"
        + load_snippet
        + "    return-void\n"
        ".end method\n"
    )
    if ".end class" in text:
        text = text.replace(".end class", method + ".end class", 1)
    else:
        text = text + method
    open(path, "w", encoding="utf-8").write(text)
    print(f"added onCreate with gadget load in {path}")


def synthesize_application(decoded, manifest_path, manifest_text, package):
    fqcn = f"{package}.GadgetApp" if package else "GadgetApp"
    rel = fqcn.replace(".", "/") + ".smali"
    path = os.path.join(decoded, "smali", rel)
    os.makedirs(os.path.dirname(path), exist_ok=True)
    descriptor = "L" + fqcn.replace(".", "/") + ";"
    open(path, "w", encoding="utf-8").write(
        f""".class public {descriptor}
.super Landroid/app/Application;
.source "GadgetApp.java"

.method public constructor <init>()V
    .locals 0
    invoke-direct {{p0}}, Landroid/app/Application;-><init>()V
    return-void
.end method
"""
    )
    short_name = fqcn[len(package):] if package and fqcn.startswith(package) else fqcn
    patched, n = re.subn(r"<application\b", f'<application android:name="{short_name}"', manifest_text, count=1)
    if n == 0:
        raise SystemExit("could not insert android:name into <application>")
    open(manifest_path, "w", encoding="utf-8").write(patched)
    print(f"synthesized application {fqcn}")
    return path


def main():
    if len(sys.argv) != 2:
        raise SystemExit(__doc__)
    decoded = sys.argv[1]
    manifest_path = os.path.join(decoded, "AndroidManifest.xml")
    manifest_text, package, name = app_package_and_name(manifest_path)
    if not name:
        path = synthesize_application(decoded, manifest_path, manifest_text, package)
    else:
        fqcn = fqcn_of(package, name)
        path = find_smali(decoded, fqcn)
        if path is None:
            raise SystemExit(f"smali not found for application class {fqcn} under {decoded}/smali*")
    patch_smali(path)


if __name__ == "__main__":
    main()
