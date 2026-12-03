"""Offline source evidence for PT02 projectile lifecycle and PT03 damage cadence."""
import argparse
import hashlib
import json
from pathlib import Path

SOURCE_SHA = "3d9e1992404313bc2e2652d46a5838160ef721e2ad559fdd7455f3c54f8ac1ed"
FUNCTIONS = {"shootWeapon": (100391, 325), "playerLogic": (108000, 5938),
             "goonAI": (115409, 3947)}
# Source parent, stand/walk/retreat/attack/hurt children, plus player parent.
CLIPS = (691, 880, 799, 824, 834, 847, 854, 964, 883, 915, 923, 939, 944,
         1365, 1340, 1348, 1349, 1358, 1362)


def select_evidence(blocks, symbols):
    globals_found = {}
    for name, (offset, size) in FUNCTIONS.items():
        matches = []
        for block in blocks:
            if block.get("context") != "root" or block.get("frame") != 15:
                continue
            ops = block["actions"]
            for i, op in enumerate(ops):
                if op.get("body_offset") != offset:
                    continue
                binding = op.get("function", "")
                if not binding and i and ops[i - 1].get("op") == "Push":
                    values = ops[i - 1].get("values", [])
                    if values:
                        value = values[-1]
                        binding = value.get("resolved") if value.get("resolved") is not None else value.get("value")
                assert binding == name, (name, binding)
                assert op.get("op") == "DefineFunction2" and op.get("code_size") == size and op.get("body"), name
                matches.append({"tag_offset": block["tag_offset"], "function": op,
                                "preceding_actions": ops[max(0, i-2):i], "following_actions": ops[i+1:i+3]})
        assert len(matches) == 1, (name, len(matches))
        globals_found[name] = matches[0]
    clip_evidence = {}
    for sid in CLIPS:
        metadata = symbols[str(sid)]
        selected = [b for b in blocks if b.get("context") == f"sprite:{sid}"]
        assert len(selected) == metadata["action_blocks"], (sid, len(selected), metadata["action_blocks"])
        clip_evidence[str(sid)] = {"frames": metadata["frames"], "labels": metadata["labels"],
                                   "action_blocks": selected}
    return globals_found, clip_evidence


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--work", required=True, type=Path)
    args = parser.parse_args()
    work = args.work
    digest = hashlib.sha256((work / "cobblebot.swf").read_bytes()).hexdigest()
    assert digest == SOURCE_SHA, digest
    reports = work / "reports"
    blocks = json.loads((reports / "actions.json").read_text(encoding="utf-8"))
    symbols = json.loads((reports / "symbols.json").read_text(encoding="utf-8"))
    functions, clips = select_evidence(blocks, symbols)
    report = {"source_sha256": digest, "root_parser_frame": 15,
              "classification": "static parsed DoAction evidence; no live Flash scheduling or ClipActions proof",
              "functions": functions, "clips": clips}
    (work / "pt03-combat-source.json").write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
    print("PT03_COMBAT_SOURCE", {k: v["function"]["body_offset"] for k, v in functions.items()},
          {k: len(v["action_blocks"]) for k, v in clips.items()})


if __name__ == "__main__":
    main()
