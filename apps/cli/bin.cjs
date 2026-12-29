#!/usr/bin/env node
const { spawn } = require("node:child_process");
const { existsSync } = require("node:fs");
const { constants } = require("node:os");
const { join } = require("node:path");

function run(args) {
  const { platform, arch } = process;
  const file = platform === "win32" ? "stophy.exe" : "stophy";
  const binary = join(__dirname, "bin", `${platform}-${arch}`, file);
  if (!existsSync(binary)) {
    process.stderr.write(`Stophy has no program for ${platform}-${arch} yet.\n`);
    process.exitCode = 1;
    return;
  }

  const child = spawn(binary, args, { stdio: "inherit" });
  const handlers = new Map();
  for (const signal of ["SIGINT", "SIGTERM"]) {
    const forward = () => platform === "win32" || child.kill(signal);
    handlers.set(signal, forward);
    process.on(signal, forward);
  }
  child.once("error", (error) => {
    process.stderr.write(`Could not start Stophy: ${error.message}\n`);
    process.exitCode = 1;
  });
  child.once("close", (code, signal) => {
    for (const [name, handler] of handlers) process.off(name, handler);
    process.exitCode = code ?? (signal ? 128 + (constants.signals[signal] ?? 0) : 1);
  });
}

module.exports = run;
if (require.main === module) run(process.argv.slice(2));
