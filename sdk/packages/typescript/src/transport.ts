import { version } from "../package.json";
import { StophyError, type StophyErrorCode } from "./errors";
import type { Reply, Warning } from "./types";

const MAX_RETRY_WAIT_SECONDS = 60;
const MAX_TIMER_MS = 2 ** 31 - 1;
const UNSENT = new Set([
  "ConnectionRefused",
  "EAI_AGAIN",
  "ECONNREFUSED",
  "ENOTFOUND",
  "UND_ERR_CONNECT_TIMEOUT",
]);
const MAY_HAVE_RUN = "It may have run and been charged. Check your usage before you send it again.";

export interface StophyOptions {
  apiKey?: string;
  baseUrl?: string;
  timeoutMs?: number;
  maxRetries?: number;
  fetch?: (url: string, init: RequestInit) => Promise<Response>;
}

export type Method = "GET" | "POST" | "PATCH" | "DELETE";

export interface Request {
  method: Method;
  path: string;
  body?: string | FormData;
  signal?: AbortSignal;
  once?: boolean;
}

export type Send = <Data extends object>(request: Request) => Promise<Data>;

interface Envelope<Data> {
  success?: boolean;
  data: Data;
  error?: { code: StophyErrorCode; message: string; param?: string };
  cost_usd?: number;
  request_id?: string;
  warnings?: Warning[];
}

const replies = new WeakMap<WeakKey, Reply>();

export function remember<Result extends object>(result: Result, reply: Reply): Result {
  replies.set(result, reply);
  return result;
}

export function replyOf<Result extends object>(result: Result): Reply {
  const reply = replies.get(result);
  if (reply === undefined) throw new TypeError("replyOf takes an object a Stophy method returned.");
  return reply;
}

export function createSend(options: StophyOptions): Send {
  const env = globalThis.process?.env;
  const apiKey = (options.apiKey ?? env?.STOPHY_API_KEY ?? "").trim();
  if (!/^[!-~]*$/.test(apiKey)) {
    const message =
      "Your Stophy API key has a space or a character that no key has. Copy it again.";
    throw new StophyError(message, { code: "unauthorized", status: 0 });
  }
  const given = options.baseUrl ?? env?.STOPHY_BASE_URL ?? "https://api.stophy.dev";
  const baseUrl = given.replace(/\/+$/, "");
  const { origin } = new URL(baseUrl);
  const { fetch = globalThis.fetch, maxRetries = 2, timeoutMs = 250_000 } = options;

  async function attempt<Data extends object>(request: Request): Promise<Data> {
    const { method, path, body, signal } = request;
    const headers = new Headers({ authorization: `Bearer ${apiKey}` });
    if (!("document" in globalThis)) headers.set("user-agent", `stophy-typescript/${version}`);
    if (body !== undefined && !(body instanceof FormData)) {
      headers.set("content-type", "application/json");
    }
    try {
      const response = await fetch(`${baseUrl}${path}`, {
        method,
        headers,
        body,
        redirect: "manual",
        signal: endsAfter(timeoutMs, signal),
      });
      return read<Data>(request, response, await response.text());
    } catch (error) {
      signal?.throwIfAborted();
      if (error instanceof StophyError || !(error instanceof Error)) throw error;
      throw lost(request, error);
    }
  }

  return async <Data extends object>(request: Request): Promise<Data> => {
    const { path } = request;
    if (!/^\/(?!\/)/.test(path) || new URL(`${baseUrl}${path}`).origin !== origin) {
      throw new TypeError("A path starts with one slash, like /v1/profiles.");
    }
    for (let tries = 0; ; tries += 1) {
      try {
        return await attempt<Data>(request);
      } catch (error) {
        if (!(error instanceof StophyError)) throw error;
        const seconds = error.retry_after ?? 2 ** tries * (0.25 + Math.random() / 4);
        if (tries >= maxRetries || seconds > MAX_RETRY_WAIT_SECONDS) throw error;
        if (!canRepeat(request, error)) throw error;
        await sleep(seconds * 1000, request.signal);
      }
    }
  };
}

function canRepeat({ method, once }: Request, { code, status }: StophyError): boolean {
  if (code === "rate_limited" || code === "connection_failed") return true;
  if (once === true) return false;
  if (method === "POST") return code === "upstream_unavailable";
  return status === 0 || status >= 500;
}

function read<Data extends object>(request: Request, response: Response, text: string): Data {
  const answer = parsed(text);
  const envelope: Envelope<Data> | undefined = answer;
  const bare: Data | undefined = answer;
  const request_id = envelope?.request_id ?? response.headers.get("x-request-id") ?? undefined;
  const { status } = response;
  if (envelope?.error !== undefined) {
    const { code, message, param } = envelope.error;
    const after = Number(response.headers.get("retry-after") ?? Number.NaN);
    const retry_after = Number.isFinite(after) ? after : undefined;
    throw new StophyError(message, { code, status, request_id, param, retry_after });
  }
  if (!response.ok || envelope === undefined || bare === undefined) {
    const message = `Stophy sent an answer we could not read, with status ${status}.`;
    throw new StophyError(warned(request, message), { code: "no_reply", status, request_id });
  }
  const { cost_usd, warnings = [] } = envelope;
  return remember(envelope.success === true ? envelope.data : bare, {
    request_id,
    cost_usd,
    warnings,
  });
}

function parsed(text: string) {
  try {
    const answer = JSON.parse(text);
    return answer instanceof Object ? answer : undefined;
  } catch {
    return undefined;
  }
}

function lost(request: Request, cause: Error & { code?: string }): StophyError {
  const inner: (Error & { code?: string }) | undefined =
    cause.cause instanceof Error ? cause.cause : undefined;
  if (UNSENT.has(inner?.code ?? cause.code ?? "")) {
    const message = `Could not reach Stophy: ${inner?.message ?? cause.message}`;
    return new StophyError(message, { code: "connection_failed", status: 0, cause });
  }
  const message = `No answer from Stophy: ${cause.message}`;
  return new StophyError(warned(request, message), { code: "no_reply", status: 0, cause });
}

function warned({ method }: Request, message: string): string {
  return method === "POST" ? `${message} ${MAY_HAVE_RUN}` : message;
}

export function endsAfter(ms: number, signal?: AbortSignal): AbortSignal {
  const timeout = AbortSignal.timeout(Math.min(ms, MAX_TIMER_MS));
  return signal === undefined ? timeout : AbortSignal.any([signal, timeout]);
}

export function sleep(ms: number, signal?: AbortSignal): Promise<void> {
  return new Promise((resolve, reject) => {
    const stop = () => {
      clearTimeout(timer);
      reject(signal?.reason);
    };
    const timer = setTimeout(() => {
      signal?.removeEventListener("abort", stop);
      resolve();
    }, ms);
    if (signal?.aborted) stop();
    else signal?.addEventListener("abort", stop, { once: true });
  });
}
