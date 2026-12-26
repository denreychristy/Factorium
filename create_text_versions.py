# Factorium - text_versions/create_text_versions.py

# ================================================================================================ #
# region: Imports
# ================================================================================================ #

from os import walk
from pathlib import Path

# endregion

# ================================================================================================ #
# region: Constants
# ================================================================================================ #

IGNORED_FOLDERS: set[str] = {
	"dist",
	".git",
	"target",
	"text_versions",
}

IGNORED_FILES: set[str] = {
	"Cargo.lock",
	"create_text_versions.py",
	".gitignore",
	"LICENSE",
}

# endregion

# ================================================================================================ #
# region: function create_text_versoins
# ================================================================================================ #

def create_text_versions() -> None:
	output_root = Path("text_versions")

	for directory, subdirectory, files in walk("."):
		subdirectory[:] = [s for s in subdirectory if s not in IGNORED_FOLDERS]
		files[:] = [f for f in files if f not in IGNORED_FILES]

		dir_path = Path(directory)
		if set(dir_path.parts) & IGNORED_FOLDERS:
			continue

		for file_name in files:
			src_path = dir_path / file_name
			rel_path = src_path.relative_to(".")
			dst_path = output_root / f"{rel_path}.txt"

			dst_path.parent.mkdir(parents=True, exist_ok=True)

			content = src_path.read_text(encoding="utf-8")
			dst_path.write_text(content, encoding="utf-8")

# endregion

# ================================================================================================ #
# region: Entry Point
# ================================================================================================ #

if __name__ == "__main__":
	create_text_versions()

# endregion

# ================================================================================================ #