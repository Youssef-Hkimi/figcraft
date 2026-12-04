"""Phase 2 proof: a shop screen in the owner's house style, as a `figcraft-cli run` script.

The design is made only through FigCraft commands (frame.create, shape.rectangle, text.create,
image.place) using the house components from the owner's roblox-gui-style skill, and the script ends
with `studcraft.export.roblox`, so one run designs the shop and exports it.

Usage:
    python build_shop.py <steps.json>
    figcraft-cli run <steps.json> --out shop.figcraft > run.jsonl
    python build_shop.py --split run.jsonl <out folder>   # writes ShopGui.luau and ShopGui.json

Needs the skill's scripts folder (env ROBLOX_GUI_SKILL, default ~/.claude/skills/roblox-gui-style/
scripts): its config.py names the icon folder and the icon -> Roblox asset id map. Built at 1x
Roblox pixels (1080p reference), not the workspace's 7x concept size.
"""
import hashlib
import json
import os
import sys

SKILL = os.environ.get("ROBLOX_GUI_SKILL",
                       os.path.expanduser(r"~/.claude/skills/roblox-gui-style/scripts"))


def split(run_path, out_dir):
    """Pull the export step's Luau and JSON out of `figcraft-cli run` output lines."""
    with open(run_path, encoding="utf-8") as fh:
        for line in fh:
            line = line.strip()
            if not line.startswith("{"):
                continue
            step = json.loads(line)
            if step.get("command") != "studcraft.export.roblox":
                continue
            if not step.get("ok"):
                sys.exit(f"export failed: {step.get('error')}")
            res = step["result"]
            os.makedirs(out_dir, exist_ok=True)
            with open(os.path.join(out_dir, res["gui"] + ".luau"), "w", encoding="utf-8") as fh2:
                fh2.write(res["code"])
            with open(os.path.join(out_dir, res["gui"] + ".json"), "w", encoding="utf-8") as fh2:
                json.dump(res["json"], fh2, indent=1)
            print(res["gui"], res["objects"], "objects;", len(res["warnings"]), "warnings")
            for w in res["warnings"]:
                print("  warning:", w)
            return
    sys.exit("no studcraft.export.roblox step in the run output")


def build(out_path):
    sys.path.insert(0, SKILL)
    from config import ASSETS, ICONS  # noqa: E402  (the skill's paths)
    from house_header import header  # noqa: E402
    from house_style import (add, centered, frame, icon, label, lip_height, panel,  # noqa: E402
                             price_button, steps, window)

    W, M = 900, 22                  # window width, margin
    HEADER_H = round(W * 0.098)
    TOP = HEADER_H + M
    IW = W - 2 * M
    GAP, PAD = 16, 16
    CARD_H, BTN_H = 300, 76         # 76 px buttons stay >= 44 px on a phone
    BUNDLE_H = 130
    BUNDLE_Y = TOP + CARD_H + GAP
    H = BUNDLE_Y + BUNDLE_H + M

    win = window("Shop", 0, 0, W, H)
    header(add, win, W, "Shop", "ShopBlackOutline.png", color="yellow")

    # three product cards in an auto-layout row (exports as a UIListLayout)
    row = frame(win, "Products", M, TOP, IW, CARD_H, fills=[], layout="horizontal", gap=GAP)
    cw = (IW - 2 * GAP) / 3
    for key, file, title, price in [("Gems", "GemBlackStroke.png", "500 Gems", "49"),
                                    ("Cash", "CashBlackStroke.png", "$10K Cash", "25"),
                                    ("Potion", "PotionPurpleBlackStroke.png", "Luck Potion", "15")]:
        card = panel(row, f"{key}Card", 0, 0, cw, CARD_H)
        centered(card, title, 30, 18, cw, name="Title")
        icon(card, file, (cw - 120) / 2, 62, 120)
        by = CARD_H - lip_height(CARD_H) - PAD - BTN_H
        price_button(card, f"Buy{key}Button", price, PAD, by, cw - 2 * PAD, BTN_H)

    # starter bundle strip
    bundle = panel(win, "StarterBundle", M, BUNDLE_Y, IW, BUNDLE_H)
    face_h = BUNDLE_H - lip_height(BUNDLE_H)
    icon(bundle, "CashChestBlackStroke.png", PAD, (face_h - 96) / 2, 96)
    label(bundle, "Starter Bundle", 34, x=PAD + 96 + 14, y=18, name="Title")
    label(bundle, "x2 Cash for 1 hour", 24, x=PAD + 96 + 14, y=66, color="#8CFF3A", name="Perk")
    bw = 220
    price_button(bundle, "BuyBundleButton", "99", IW - PAD - bw, (face_h - BTN_H) / 2, bw, BTN_H)

    # image fills are stored by SHA-256; map each used icon to its uploaded Roblox asset id
    with open(ASSETS, encoding="utf-8") as fh:
        ids = json.load(fh)
    assets = {}
    for s in steps:
        path = s["params"].get("path") if s["command"] == "image.place" else None
        if path and os.path.basename(path) in ids:
            with open(path, "rb") as fh:
                assets[hashlib.sha256(fh.read()).hexdigest()] = ids[os.path.basename(path)]
    out = list(steps)
    out.append({"command": "studcraft.export.roblox",
                "params": {"id": {"$ref": "s1"}, "assets": assets}})
    with open(out_path, "w", encoding="utf-8") as fh:
        json.dump(out, fh, indent=1)
    print(len(out), "steps,", len(assets), "icons with asset ids, icons from", ICONS)


if __name__ == "__main__":
    if len(sys.argv) == 4 and sys.argv[1] == "--split":
        split(sys.argv[2], sys.argv[3])
    elif len(sys.argv) == 2:
        build(sys.argv[1])
    else:
        sys.exit(__doc__)
