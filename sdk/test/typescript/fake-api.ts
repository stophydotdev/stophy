import { createServer } from "node:http";
import { type JsonObject, Stophy, type StophyOptions } from "../../packages/typescript/src/index";

export interface Received {
  call: string;
  body: string;
  headers: Record<string, string | string[] | undefined>;
}

export type Answer =
  | { status?: number; body: object | string; headers?: Record<string, string> }
  | "drop"
  | "hang";

export const ok = (data: JsonObject, more: JsonObject = {}): Answer => ({
  body: { success: true, data, request_id: "req_1", ...more },
});

export const failure = (
  status: number,
  code: string,
  headers: Record<string, string> = {},
  param?: string,
): Answer => ({
  status,
  headers,
  body: {
    success: false,
    error: { code, message: `It was ${code}.`, param },
    cost_usd: 0,
    request_id: "req_bad",
  },
});

export async function fakeApi(answers: Answer[], options: StophyOptions = {}) {
  const received: Received[] = [];
  const server = createServer((request, response) => {
    const chunks: Buffer[] = [];
    request.on("data", (chunk: Buffer) => chunks.push(chunk));
    request.on("end", () => {
      received.push({
        call: `${request.method} ${request.url}`,
        body: Buffer.concat(chunks).toString(),
        headers: request.headers,
      });
      const answer = answers[Math.min(received.length, answers.length) - 1];
      if (answer === undefined || answer === "hang") return;
      if (answer === "drop") {
        request.socket.destroy();
        return;
      }
      const { status = 200, body, headers } = answer;
      response.writeHead(status, { "content-type": "application/json", ...headers });
      response.end(body instanceof Object ? JSON.stringify(body) : body);
    });
  });
  await new Promise<void>((resolve) => {
    server.listen(0, "127.0.0.1", resolve);
  });
  const address = server.address();
  if (!(address instanceof Object)) throw new Error("The fake API has no port");
  const baseUrl = `http://127.0.0.1:${address.port}`;
  return {
    received,
    calls: () => received.map(({ call }) => call),
    stophy: new Stophy({ apiKey: "st_test", baseUrl, ...options }),
    [Symbol.dispose]: () => {
      server.closeAllConnections();
      server.close();
    },
  };
}
