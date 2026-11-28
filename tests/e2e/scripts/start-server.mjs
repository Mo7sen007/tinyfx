// Cross-platform harness for the Playwright e2e suite.
//
// The previous config shelled out to `bash -lc`, which does not exist on
// Windows. This script installs the fixture app's dependencies, builds it with
// the compiler, and serves `dist/` on port 4173 using only Node built-ins.
//
// Set TINYFX_BIN to point at a prebuilt binary; otherwise the script runs the
// compiler through `cargo run`.

import { spawn } from "node:child_process";
import { createReadStream } from "node:fs";
import { stat } from "node:fs/promises";
import { createServer } from "node:http";
import path from "node:path";
import { fileURLToPath } from "node:url";

const here = path.dirname(fileURLToPath(import.meta.url));
const fixtureDir = path.resolve(here, "..", "fixture-app");
const compilerManifest = path.resolve(here, "..", "..", "..", "compiler", "Cargo.toml");
const distDir = path.join(fixtureDir, "dist");
const PORT = 4173;

const isWindows = process.platform === "win32";
const npmCmd = isWindows ? "npm.cmd" : "npm";

const MIME = {
  ".html": "text/html; charset=utf-8",
  ".js": "text/javascript; charset=utf-8",
  ".mjs": "text/javascript; charset=utf-8",
  ".css": "text/css; charset=utf-8",
  ".json": "application/json; charset=utf-8",
  ".map": "application/json; charset=utf-8",
  ".svg": "image/svg+xml",
  ".png": "image/png",
  ".jpg": "image/jpeg",
  ".woff2": "font/woff2",
};

function run(command, args, options = {}) {
  return new Promise((resolve, reject) => {
    const child = spawn(command, args, {
      stdio: "inherit",
      // Windows cannot execute a `.cmd`/`.bat` shim through CreateProcessW.
      // Spawning `npm.cmd` without a shell fails with EINVAL, so batch files
      // go through cmd.exe. Arguments here are static, so this is not an
      // injection surface.
      shell: isWindows && /\.(cmd|bat)$/i.test(command),
      ...options,
    });
    child.on("error", reject);
    child.on("exit", (code) => {
      if (code === 0) resolve();
      else reject(new Error(`${command} ${args.join(" ")} exited with ${code}`));
    });
  });
}

function runTinyfx(args) {
  const bin = process.env.TINYFX_BIN;
  if (bin) {
    return run(bin, args, { cwd: fixtureDir });
  }
  return run("cargo", ["run", "--quiet", "--manifest-path", compilerManifest, "--", ...args], {
    cwd: fixtureDir,
  });
}

async function resolveFile(urlPath) {
  const rel = decodeURIComponent(urlPath).replace(/^\/+/, "");
  const candidates = rel === "" ? ["index.html"] : [rel, path.join(rel, "index.html")];

  for (const candidate of candidates) {
    const full = path.join(distDir, candidate);
    // Reject traversal outside the served directory.
    if (!full.startsWith(distDir)) continue;
    try {
      const info = await stat(full);
      if (info.isFile()) return full;
    } catch {
      // try the next candidate
    }
  }
  return null;
}

function startServer() {
  const server = createServer(async (req, res) => {
    const urlPath = (req.url ?? "/").split("?")[0];
    const file = await resolveFile(urlPath);

    if (!file) {
      res.writeHead(404, { "Content-Type": "text/plain" });
      res.end("404 Not Found");
      return;
    }

    res.writeHead(200, { "Content-Type": MIME[path.extname(file)] ?? "application/octet-stream" });
    createReadStream(file).pipe(res);
  });

  return new Promise((resolve) => {
    server.listen(PORT, "127.0.0.1", () => {
      console.log(`[e2e] serving ${distDir} on http://127.0.0.1:${PORT}`);
      resolve(server);
    });
  });
}

async function main() {
  await run(npmCmd, ["install", "--no-fund", "--no-audit"], { cwd: fixtureDir });
  await runTinyfx(["build", "--config", "tinyfx.toml"]);
  await startServer();
}

main().catch((error) => {
  console.error("[e2e] harness failed:", error.message);
  process.exit(1);
});
