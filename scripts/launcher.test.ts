import { expect, test } from "bun:test";
import { chmodSync, cpSync, mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const LAUNCHER = new URL("../cli/bin.cjs", import.meta.url).pathname;

const PROGRAM = `#!/bin/sh
trap 'echo interrupted; exit 7' INT
echo ready
for _ in 1 2 3 4 5 6 7 8 9 10; do sleep 0.1; done
echo finished
`;

async function interrupted(platform: string, file: string) {
  const folder = mkdtempSync(join(tmpdir(), "launcher-"));
  const programs = join(folder, "bin", `${platform}-${process.arch}`);
  mkdirSync(programs, { recursive: true });
  cpSync(LAUNCHER, join(folder, "bin.cjs"));
  writeFileSync(join(programs, file), PROGRAM);
  chmodSync(join(programs, file), 0o755);
  writeFileSync(
    join(folder, "platform.cjs"),
    `Object.defineProperty(process, "platform", { value: "${platform}" });`,
  );
  const launcher = Bun.spawn(["node", "-r", "./platform.cjs", "bin.cjs"], {
    cwd: folder,
    stdout: "pipe",
  });
  let text = "";
  for await (const chunk of launcher.stdout) {
    if (text === "") launcher.kill("SIGINT");
    text += new TextDecoder().decode(chunk);
  }
  return { code: await launcher.exited, text };
}

test("the launcher passes Ctrl-C on and waits for the program", async () => {
  expect(await interrupted(process.platform, "stophy")).toEqual({
    code: 7,
    text: "ready\ninterrupted\n",
  });
});

test("on Windows the launcher only waits, because the console tells the program", async () => {
  expect(await interrupted("win32", "stophy.exe")).toEqual({ code: 0, text: "ready\nfinished\n" });
});
