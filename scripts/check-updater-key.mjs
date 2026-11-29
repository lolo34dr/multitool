import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";

const root = resolve(fileURLToPath(new URL("..", import.meta.url)));
const config = JSON.parse(readFileSync(resolve(root, "src-tauri/tauri.conf.json"), "utf8"));
const publicKey = config.plugins?.updater?.pubkey;

if (typeof publicKey !== "string" || publicKey.trim() === "" || publicKey.startsWith("REPLACE_")) {
  console.error("The updater public key is not configured. Generate a Tauri signer key pair and set plugins.updater.pubkey before releasing.");
  process.exit(1);
}

console.log("The updater public key is configured.");
