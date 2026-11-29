import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";

const root = resolve(fileURLToPath(new URL("..", import.meta.url)));
const packageJson = JSON.parse(readFileSync(resolve(root, "package.json"), "utf8"));
const tauriConfig = JSON.parse(readFileSync(resolve(root, "src-tauri/tauri.conf.json"), "utf8"));
const cargoToml = readFileSync(resolve(root, "src-tauri/Cargo.toml"), "utf8");
const cargoPackage = cargoToml.match(/^\[package\][\s\S]*?^version\s*=\s*"([^"]+)"/m);
const versions = {
  packageJson: packageJson.version,
  cargoToml: cargoPackage?.[1],
  tauriConfig: tauriConfig.version,
};
const workflowTag = process.env.GITHUB_REF_TYPE === "tag" ? process.env.GITHUB_REF_NAME : undefined;
const tag = process.argv[2] ?? workflowTag ?? `v${versions.packageJson}`;

if (!tag || !/^v\d+\.\d+\.\d+(?:-[0-9A-Za-z.-]+)?$/.test(tag)) {
  console.error("Release tags must use semantic versioning, for example v0.1.0.");
  process.exit(1);
}

const expectedTag = `v${versions.packageJson}`;
const mismatched = Object.entries(versions).filter(([, version]) => version !== packageJson.version);
if (mismatched.length > 0 || tag !== expectedTag) {
  console.error(`Release tag ${tag} must match ${expectedTag}.`);
  for (const [file, version] of Object.entries(versions)) {
    console.error(`  ${file}: ${version ?? "missing"}`);
  }
  process.exit(1);
}

console.log(`Release version ${tag} is consistent across the application manifests.`);
