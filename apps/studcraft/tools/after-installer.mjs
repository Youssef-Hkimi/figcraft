// After `npm run installer`: the installer build renames the app to StudCraft.exe (the installed
// program's own name, so the setup never closes a developer's running studcraft-app.exe). Put the
// usual `target/release/studcraft-app.exe` back beside it, so everyday runs keep their path.
import { copyFileSync, existsSync } from "node:fs";
import { fileURLToPath } from "node:url";

const release = fileURLToPath(new URL("../../../target/release/", import.meta.url));
const built = release + "StudCraft.exe";
const usual = release + "studcraft-app.exe";
if (existsSync(built) && !existsSync(usual)) {
  copyFileSync(built, usual);
  console.log("Put target/release/studcraft-app.exe back");
}
