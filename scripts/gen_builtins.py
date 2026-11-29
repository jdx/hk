#!/usr/bin/env python3
"""Generate pkl/Builtins.pkl and pkl/builtins_meta.json from all builtins/*.pkl files."""

import glob
import json
import os
import subprocess
import sys
import tempfile

COMMAND_FIELDS = ("check", "check_list_files", "check_diff", "fix")

HEADER = """\
// THIS FILE IS GENERATED: Run 'mise run pkl:gen' to generate.

import "Config.pkl" as Config

/// Indicator for detecting if a builtin is relevant to a project
class ProjectIndicator {
  /// Exact file path to check for existence
  file: String?

  /// Glob pattern to match any file
  glob: String?

  /// Whether the glob should match files below the project root
  recursive: Boolean?

  /// Content pattern to grep for (requires file to be set)
  contains: String?

  /// Regular expression matched against each line of the file (requires file to be set)
  contains_regex: String?
}

/// Internal class for annotating hk builtins for documentation generation
class meta extends Annotation {
  /// Category for documentation grouping (e.g., "JavaScript/TypeScript", "Python", "Rust")
  category: String?

  /// Human-readable description of the step for documentation
  description: String?

  /// Project indicators for auto-detection
  project_indicators: Listing<ProjectIndicator>?

  /// mise tools that install the executables the step runs, as `mise use` arguments
  /// (e.g. `shfmt` or `npm:eslint`). Omitted for steps that need nothing installed.
  mise_tools: List<String>?

  /// Project or documentation URL for tools mise cannot install
  homepage: String?
}

"""


def validate_effect_coverage():
    # Plain `--format json` can't render a `Regex` (a builtin's `glob` may be
    # one), so render `all` with a converter. Only the command effects are read.
    result = subprocess.run(
        [
            "pkl",
            "eval",
            "pkl/Builtins.pkl",
            "-x",
            "new JsonRenderer { converters { [Regex] = (r) -> r.pattern } }.renderValue(all)",
        ],
        capture_output=True,
        text=True,
        check=True,
    )
    builtins = json.loads(result.stdout)
    missing = []
    for name, step in builtins.items():
        if not isinstance(step, dict):
            continue
        for field in COMMAND_FIELDS:
            command = step.get(field)
            if command is not None and (
                not isinstance(command, dict)
                or command.get("effect") not in {"read", "write", "destructive"}
            ):
                missing.append(f"{name}.{field}")
    if missing:
        raise RuntimeError(
            "builtin commands missing effects:\n  " + "\n  ".join(sorted(missing))
        )


def main():
    # Generate pkl/Builtins.pkl. Each builtin is imported by its own literal
    # `import("...")` expression instead of one `import*` glob: evaluating a
    # glob import evaluates every module it matches, so a config using one
    # builtin used to pay for all of them.
    with open("pkl/Builtins.pkl", "w", newline="\n") as f:
        f.write(HEADER)
        for filepath in sorted(glob.glob("pkl/builtins/*.pkl")):
            filename = os.path.splitext(os.path.basename(filepath))[0]
            identifier = filename.replace("-", "_")
            f.write(f'{identifier} = import("builtins/{filename}.pkl").{identifier}\n')

        f.write("\n// Internal inventory used by builtin tests and documentation generation.\n")
        f.write("all = new Mapping<String, Config.Step> {\n")
        for filepath in sorted(glob.glob("pkl/builtins/*.pkl")):
            filename = os.path.splitext(os.path.basename(filepath))[0]
            identifier = filename.replace("-", "_")
            f.write(f'  ["{identifier}"] = {identifier}\n')
        f.write("}\n")

    # pkl format (exits 11 after formatting, ignore that)
    subprocess.run(["pkl", "format", "--write", "pkl/Builtins.pkl"])
    validate_effect_coverage()

    # Generate builtins metadata JSON for build script
    reflect_script = os.path.join(os.getcwd(), "scripts", "reflect.pkl")
    if sys.platform == "win32":
        reflect_uri = "file:///" + reflect_script.replace("\\", "/")
    else:
        reflect_uri = "file://" + reflect_script

    entries = []
    for filepath in sorted(glob.glob("pkl/builtins/*.pkl")):
        filename = os.path.splitext(os.path.basename(filepath))[0]
        identifier = filename.replace("-", "_")
        # Use pkl reflection to extract metadata
        try:
            result = subprocess.run(
                [
                    "pkl",
                    "eval",
                    filepath,
                    "--format",
                    "json",
                    "-x",
                    f'import("{reflect_uri}").render(module)',
                ],
                capture_output=True,
                text=True,
                timeout=30,
            )
            if result.returncode != 0:
                print(f"{filepath}: {result.stderr}", file=sys.stderr)
                continue
            raw_json = result.stdout
        except Exception:
            continue

        try:
            data = json.loads(raw_json)
            props = data.get("moduleClass", {}).get("properties", {})
            for name, prop in props.items():
                category = ""
                description = ""
                project_indicators = []
                mise_tools = []

                for ann in prop.get("annotations", []):
                    if "category" in ann:
                        category = ann["category"]
                    if "description" in ann:
                        description = ann["description"]
                    if "project_indicators" in ann:
                        indicators = ann["project_indicators"]
                        if isinstance(indicators, list):
                            project_indicators = indicators
                    if "mise_tools" in ann and isinstance(ann["mise_tools"], list):
                        mise_tools = ann["mise_tools"]

                entries.append(
                    {
                        "name": name,
                        "category": category,
                        "description": description,
                        "project_indicators": project_indicators,
                        "mise_tools": mise_tools,
                    }
                )
                break  # Only first property (the builtin definition)
        except Exception:
            continue

    # Write atomically
    fd, tmpfile = tempfile.mkstemp(
        dir="pkl", prefix="builtins_meta.json.", suffix=".tmp"
    )
    try:
        with os.fdopen(fd, "w", newline="\n") as f:
            json.dump(entries, f, indent=None)
            f.write("\n")
        os.replace(tmpfile, "pkl/builtins_meta.json")
    except Exception:
        os.unlink(tmpfile)
        raise

    print("pkl/builtins_meta.json")


if __name__ == "__main__":
    main()
