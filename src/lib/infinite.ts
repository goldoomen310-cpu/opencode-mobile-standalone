/**
 * OpenCode Infinite recovery helpers (ported from jekooo/opencode-infinite).
 * Detects free-tier usage/rate limits and rotates HTTP proxies for the local
 * standalone opencode server so sessions can resume seamlessly.
 */

export const DEFAULT_PROXY_LIST_URL =
  "https://api.proxyscrape.com/v4/free-proxy-list/get?request=display_proxies&protocol=http&proxy_format=protocolipport&format=text"

const PAT_NOOP =
  /context_length_exceeded|maximum context length|context window|invalid_api_key|authentication_error|model_not_found/i

const PAT_ROTATE =
  /usage limit|quota exceeded|free[- ]tier|daily limit|monthly limit|credit balance|insufficient_quota|billing/i

const PAT_ASK =
  /rate limit|rate_limit_exceeded|too many requests|status(Code)?[=: ]*429|HTTP 429/i

export type ErrorRecoveryAction = "rotate" | "ask" | "noop"

export function classifyOpenCodeError(message: string): ErrorRecoveryAction {
  if (!message) return "noop"
  if (PAT_NOOP.test(message)) return "noop"
  if (PAT_ROTATE.test(message)) return "rotate"
  if (PAT_ASK.test(message)) return "ask"
  return "noop"
}

export const classifyInfiniteError = classifyOpenCodeError

export function parseProxyList(raw: string): string[] {
  const seen = new Set<string>()
  const out: string[] = []
  for (const line of raw.split(/\r?\n/)) {
    const trimmed = line.trim()
    if (!trimmed || trimmed.startsWith("#")) continue
    const match = trimmed.match(/(?:https?:\/\/)?(\d{1,3}(?:\.\d{1,3}){3}:\d{2,5})/i)
    if (!match) continue
    const normalized = `http://${match[1]}`
    if (!seen.has(normalized)) {
      seen.add(normalized)
      out.push(normalized)
    }
  }
  return out
}

export async function fetchProxyCandidates(
  sourceUrl: string = DEFAULT_PROXY_LIST_URL,
  customProxiesRaw: string = "",
): Promise<string[]> {
  const custom = customProxiesRaw.trim() ? parseProxyList(customProxiesRaw) : []
  if (!sourceUrl.trim() || sourceUrl.trim() === "-") {
    return custom
  }

  const controller = new AbortController()
  const timer = setTimeout(() => controller.abort(), 10_000)
  try {
    const res = await fetch(sourceUrl.trim(), { signal: controller.signal })
    if (!res.ok) {
      return custom
    }
    const text = await res.text()
    const fetched = parseProxyList(text)
    return Array.from(new Set([...custom, ...fetched]))
  } catch {
    return custom
  } finally {
    clearTimeout(timer)
  }
}

export async function probeFastestProxy(
  candidates: string[],
  excludeProxy?: string | null,
  maxToProbe = 12,
): Promise<string | null> {
  const list = candidates.filter((p) => p !== excludeProxy).slice(0, maxToProbe)
  if (list.length === 0) return candidates[0] ?? null
  // Fast reachability check on proxy TCP host:port via HTTP CONNECT/GET timeout
  const batchSize = 6
  for (let i = 0; i < list.length; i += batchSize) {
    const batch = list.slice(i, i + batchSize)
    const results = await Promise.all(
      batch.map(async (proxy) => {
        const controller = new AbortController()
        const timer = setTimeout(() => controller.abort(), 2000)
        try {
          const res = await fetch(proxy, { method: "HEAD", signal: controller.signal })
          return res.status > 0 ? proxy : null
        } catch {
          return null
        } finally {
          clearTimeout(timer)
        }
      }),
    )
    const hit = results.find(Boolean)
    if (hit) return hit
  }
  return list[0] ?? null
}
