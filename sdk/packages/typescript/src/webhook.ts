import { StophyError } from "./errors";
import type { WebhookEvent } from "./types";

const TOLERANCE_SECONDS = 300;

const refused = (message: string) =>
  new StophyError(message, { code: "invalid_signature", status: 0 });

const fromHex = (hex: string) =>
  Uint8Array.from(hex.match(/../gu) ?? [], (byte) => Number.parseInt(byte, 16));

export async function readWebhook(
  body: string,
  signature: string | null | undefined,
  secret: string,
): Promise<WebhookEvent> {
  if (!secret) throw new TypeError("readWebhook needs your webhook signing secret");
  const parts = (signature ?? "").split(",").map((part) => part.trim());
  const [time = ""] = parts.flatMap((part) => /^t=(\d+)$/.exec(part)?.[1] ?? []);
  const text = new TextEncoder();
  const algorithm = { name: "HMAC", hash: "SHA-256" };
  const key = await crypto.subtle.importKey("raw", text.encode(secret), algorithm, false, [
    "verify",
  ]);
  const signed = text.encode(`${time}.${body}`);
  const checks = parts
    .flatMap((part) => /^v1=([0-9a-f]{64})$/.exec(part)?.[1] ?? [])
    .map((digest) => crypto.subtle.verify("HMAC", key, fromHex(digest), signed));
  if (!(await Promise.all(checks)).includes(true)) {
    throw refused("This webhook was not signed with your secret.");
  }
  if (!(Math.abs(Date.now() / 1000 - Number(time)) <= TOLERANCE_SECONDS)) {
    throw refused("This webhook was signed more than 5 minutes ago.");
  }
  const event: WebhookEvent = JSON.parse(body);
  return event;
}
