#!/usr/bin/env python3
"""Mirror source directories into `text_versions/` with `.txt` extensions for notebook upload."""

from pathlib import Path
import shutil

SOURCE_DIRS = [
    Path("crates/sim/src"),
    Path("crates/web/src"),
    Path("web"),
]

TARGET_EXTENSIONS = {".rs", ".js", ".html", ".css"}
OUTPUT_ROOT = Path("text_versions")


def export_text_versions(clean_first: bool = True) -> list[Path]:
    project_root = Path(__file__).resolve().parent
    output_base = project_root / OUTPUT_ROOT

    if clean_first and output_base.exists():
        shutil.rmtree(output_base)

    output_base.mkdir(parents=True, exist_ok=True)
    exported_files: list[Path] = []

    for rel_dir in SOURCE_DIRS:
        src_dir = project_root / rel_dir
        if not src_dir.exists():
            print(f"Skipping missing directory: {rel_dir}")
            continue

        for file_path in sorted(src_dir.rglob("*")):
            if not file_path.is_file():
                continue
            if file_path.suffix.lower() not in TARGET_EXTENSIONS:
                continue

            rel_file = file_path.relative_to(project_root)
            out_file = (output_base / rel_file).with_suffix(".txt")
            out_file.parent.mkdir(parents=True, exist_ok=True)

            content = file_path.read_text(encoding="utf-8")
            out_file.write_text(content, encoding="utf-8")
            exported_files.append(out_file.relative_to(project_root))

    return exported_files


if __name__ == "__main__":
    written = export_text_versions(clean_first=True)
    print(f"Exported {len(written)} files to '{OUTPUT_ROOT}/':")
    for path in written:
        print(f"  - {path}")