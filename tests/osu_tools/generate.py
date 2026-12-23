#!/usr/bin/env python3
"""Generate `cases.rs` from the output of osu-tools' `simulate` command.

usage: python3 tests/osu_tools/generate.py <command to run osu-tools ...>
e.g.:  python3 tests/osu_tools/generate.py dotnet path/to/PerformanceCalculator.dll

Only use output of the C# code as expected values, never output of this
library. osu-tools references released versions of osu! by default; to use the
latest commit, let its project files reference a local clone of ppy/osu instead
(see `UseLocalOsu.sh` in the osu-tools repository).

`TaikoDifficultyAttributes` doesn't serialize all of its values. The current
file was generated after adding `[JsonProperty]` for the mechanical, reading,
colour, and stamina difficulty; without it they will be missing in the cases.
"""

import json
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
MODES = {"osu": "Osu", "taiko": "Taiko", "catch": "Catch", "mania": "Mania"}

OSU = "resources/2785319.osu"
TAIKO = "resources/1028484.osu"
CATCH = "resources/2118524.osu"
MANIA = "resources/1638954.osu"
MAPS = "tests/osu_tools/maps/"

# (map, mode, mods, extra arguments of osu-tools)
#
# The setting of a mod is specified like `DT:speed_change=1.27`. The only
# supported settings are the ones in `SETTINGS`.
SETTINGS = {
    "speed_change": "clock_rate",
    "approach_rate": "ar",
    "circle_size": "cs",
    "overall_difficulty": "od",
}

OSU_MISSES = "--misses 7 --goods 21 --mehs 3 --combo 411"
OSU_LAZER = f"{OSU_MISSES} --large-tick-misses 2 --slider-tail-misses 9"

CASES = [
    # osu!standard
    (OSU, "osu", "", OSU_LAZER),
    (OSU, "osu", "CL", OSU_MISSES),
    (OSU, "osu", "CL", "--goods 12 --combo 640"),
    (OSU, "osu", "CL", f"{OSU_MISSES} --legacy-total-score 3456789"),
    (OSU, "osu", "CL HD DT", f"{OSU_MISSES} --legacy-total-score 5000000"),
    (OSU, "osu", "CL EZ", "--goods 30 --combo 640 --legacy-total-score 4000000"),
    (OSU, "osu", "HD DT", OSU_LAZER),
    (OSU, "osu", "HD HR FL", OSU_LAZER),
    (OSU, "osu", "EZ HD HT", OSU_LAZER),
    (OSU, "osu", "DT:speed_change=1.27", OSU_LAZER),
    (OSU, "osu", "HT:speed_change=0.63 FL", OSU_LAZER),
    (OSU, "osu", "DA:approach_rate=10.7,circle_size=6.2,overall_difficulty=10.4", OSU_LAZER),
    (OSU, "osu", "DA:approach_rate=2.5 HD", OSU_LAZER),
    (OSU, "osu", "RX", OSU_LAZER),
    (OSU, "osu", "RX DA:overall_difficulty=0", OSU_LAZER),
    (OSU, "osu", "AP HR", OSU_LAZER),
    (OSU, "osu", "TD HD", OSU_LAZER),
    (OSU, "osu", "NF SO", OSU_LAZER),
    (OSU, "osu", "TC", OSU_LAZER),
    (OSU, "osu", "BL", OSU_LAZER),
    (OSU, "osu", "MG FL", OSU_LAZER),
    (OSU, "osu", "DF FL", OSU_LAZER),
    (MAPS + "osu_v128.osu", "osu", "", "--misses 1 --goods 4"),
    (MAPS + "osu_v128.osu", "osu", "HD DT", "--misses 1 --goods 4"),
    (MAPS + "osu_v128.osu", "osu", "HR CL", "--goods 4"),
    (MAPS + "osu_stacks_v14.osu", "osu", "", "--goods 2"),
    (MAPS + "osu_stacks_v14.osu", "osu", "HD", "--goods 2"),
    (MAPS + "osu_stacks_v5.osu", "osu", "", "--goods 2"),
    (MAPS + "osu_stacks_v5.osu", "osu", "EZ", "--goods 2"),
    # osu!taiko
    (TAIKO, "taiko", "", "--misses 3 --goods 17"),
    (TAIKO, "taiko", "CL", "--misses 3 --goods 17"),
    (TAIKO, "taiko", "HD HR", "--misses 3 --goods 17"),
    (TAIKO, "taiko", "EZ HD", "--misses 3 --goods 17"),
    (TAIKO, "taiko", "DT:speed_change=1.27 FL", "--misses 3 --goods 17"),
    (TAIKO, "taiko", "RX", "--misses 3 --goods 17"),
    (OSU, "taiko", "", "--misses 3 --goods 17"),
    (OSU, "taiko", "HD DT", "--misses 3 --goods 17"),
    (OSU, "taiko", "CL HD FL", "--misses 3 --goods 17"),
    (MAPS + "taiko_gaps.osu", "taiko", "", "--misses 1 --goods 2"),
    (MAPS + "taiko_gaps.osu", "taiko", "DT", "--misses 1 --goods 2"),
    # osu!catch
    (CATCH, "catch", "", "--misses 5 --percent-combo 60"),
    (CATCH, "catch", "CL", "--misses 5 --percent-combo 60"),
    (CATCH, "catch", "HD HR", "--misses 5 --percent-combo 60"),
    (CATCH, "catch", "EZ FL", "--misses 5 --percent-combo 60"),
    (CATCH, "catch", "MR", "--misses 5 --percent-combo 60"),
    (CATCH, "catch", "DT:speed_change=1.27", "--misses 5 --percent-combo 60"),
    (OSU, "catch", "", "--misses 5 --percent-combo 60"),
    (OSU, "catch", "HR DT", "--misses 5 --percent-combo 60"),
    (OSU, "catch", "MR", "--misses 5 --percent-combo 60"),
    (MAPS + "catch_linear.osu", "catch", "", ""),
    (MAPS + "catch_linear.osu", "catch", "HR", "--misses 2 --percent-combo 50"),
    (MAPS + "catch_linear.osu", "catch", "DT", "--misses 2 --percent-combo 50"),
    # osu!mania
    (MANIA, "mania", "", "--misses 4 --mehs 2 --oks 5 --goods 20 --greats 80"),
    (MANIA, "mania", "CL", "--misses 4 --mehs 2 --oks 5 --goods 20 --greats 80"),
    (MANIA, "mania", "HT:speed_change=0.63", "--misses 4 --mehs 2 --oks 5"),
    (MANIA, "mania", "HO", "--misses 4 --mehs 2 --oks 5"),
    (MANIA, "mania", "IN", "--misses 4 --mehs 2 --oks 5"),
    (MANIA, "mania", "NF EZ", "--misses 4 --mehs 2 --oks 5"),
    (OSU, "mania", "", "--misses 4 --mehs 2 --oks 5"),
    (OSU, "mania", "4K DT", "--misses 4 --mehs 2 --oks 5"),
    (OSU, "mania", "8K", "--misses 4 --mehs 2 --oks 5"),
    (OSU, "mania", "DS", "--misses 4 --mehs 2 --oks 5"),
    (OSU, "mania", "DS 7K", "--misses 4 --mehs 2 --oks 5"),
    (OSU, "mania", "IN", "--misses 4 --mehs 2 --oks 5"),
    (MAPS + "mania_12k.osu", "mania", "", "--misses 1 --oks 3"),
    (MAPS + "mania_12k.osu", "mania", "HO", "--misses 1 --oks 3"),
    (MAPS + "mania_12k.osu", "mania", "IN", "--misses 1 --oks 3"),
]


def simulate(command, path, mode, mods, args):
    full = [*command, "simulate", mode, str(ROOT / path), "-j"]

    for mod in mods.split():
        acronym, _, settings = mod.partition(":")
        full += ["-m", acronym]

        for setting in filter(None, settings.split(",")):
            full += ["-o", f"{acronym}_{setting}"]

    output = subprocess.run(full + args.split(), check=True, capture_output=True, text=True).stdout

    return json.loads(output[output.index("{") :])


def pairs(attrs, indent):
    def value(v):
        if isinstance(v, str):  # "NaN" or "Infinity"
            raise ValueError(f"unsupported value {v}")

        return repr(float(v))

    lines = [f'{indent}("{k}", {value(v)}),\n' for k, v in attrs.items() if v is not None]

    return "".join(lines)


def main():
    command = sys.argv[1:]

    if not command:
        sys.exit(__doc__)

    out = "// Generated by `generate.py`, do not edit.\n\nuse super::*;\n\npub const CASES: &[Case] = &[\n"

    for path, mode, mods, args in CASES:
        print(path, mode, mods, args)
        res = simulate(command, path, mode, mods, args)
        acronyms = [mod.partition(":")[0] for mod in mods.split()]
        settings = [
            setting.split("=")
            for mod in mods.split()
            for setting in filter(None, mod.partition(":")[2].split(","))
        ]
        legacy = args.split("--legacy-total-score ")[1].split()[0] if "legacy" in args else None

        out += "    Case {\n"
        out += f'        path: "{path}",\n'
        out += f"        mode: GameMode::{MODES[mode]},\n"
        # DA only provides settings
        out += f'        mods: "{"".join(m for m in acronyms if m not in ("CL", "DA"))}",\n'
        out += "        settings: &["
        out += ", ".join(f'("{SETTINGS[k]}", {float(v)!r})' for k, v in settings)
        out += "],\n"
        out += f"        lazer: {str('CL' not in acronyms).lower()},\n"
        out += f"        legacy_total_score: {f'Some({legacy})' if legacy else None},\n"
        out += f"        combo: {res['score']['combo']},\n"
        out += "        statistics: &[\n"
        out += "".join(
            f'            ("{k}", {v}),\n' for k, v in res["score"]["statistics"].items()
        )
        out += "        ],\n        difficulty: &[\n"
        out += pairs(res["difficulty_attributes"], " " * 12)
        out += "        ],\n        performance: &[\n"
        out += pairs(res["performance_attributes"], " " * 12)
        out += "        ],\n    },\n"

    out += "];\n"
    (ROOT / "tests/osu_tools/cases.rs").write_text(out)


if __name__ == "__main__":
    main()
