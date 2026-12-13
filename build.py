"""Build, test in SolidCraft and package the command plugin. Run with Python 3.9+."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import zipfile

ROOT = Path(__file__).resolve().parent
PLUGIN = ROOT / "bearing-generator"


def run(*cmd):
    subprocess.run(cmd, cwd=ROOT, check=True)


def main():
    cli = os.environ.get("SOLIDCRAFT_CLI") or shutil.which("solidcraft-cli")
    if not cli:
        cli = Path(os.environ.get("ProgramFiles", "C:/Program Files")) / "SolidCraft/solidcraft-cli.exe"
        if not cli.is_file():
            raise SystemExit("Set SOLIDCRAFT_CLI to the path to solidcraft-cli.")
    manifest = json.loads((PLUGIN / "plugin.json").read_text(encoding="utf-8"))
    run("cargo", "+stable", "build", "--locked", "--release", "--target", "wasm32-unknown-unknown")
    run("cargo", "+stable", "run", "--locked", "--manifest-path", "package/Cargo.toml")
    # SolidCraft resolves dialog artwork relative to the installed plugin.
    for folder in ("icons", "views"):
        shutil.copytree(ROOT / "images" / folder, PLUGIN / folder, dirs_exist_ok=True)
    run(cli, "plugin", "check", PLUGIN)
    run(cli, "plugin", "test", PLUGIN, "--require-cases")
    output = ROOT / f"{manifest['id']}-{manifest['version']}.zip"
    files = [PLUGIN / "plugin.json", PLUGIN / manifest["runtime"]["module"]]
    files.extend(PLUGIN / "views" / p.name for p in sorted((ROOT / "images/views").glob("*.png")))
    files.extend(PLUGIN / "icons" / p.name for p in sorted((ROOT / "images/icons").glob("*.svg")))
    with zipfile.ZipFile(output, "w") as archive:
        for path in files:
            record = zipfile.ZipInfo(path.relative_to(PLUGIN).as_posix())
            archive.writestr(record, path.read_bytes(), compress_type=zipfile.ZIP_DEFLATED)
        for name in ("LICENSE", "NOTICE"):
            record = zipfile.ZipInfo(name)
            archive.writestr(record, (ROOT / name).read_bytes(), compress_type=zipfile.ZIP_DEFLATED)
    run(cli, "plugin", "check", output)
    print(output)


if __name__ == "__main__":
    main()
