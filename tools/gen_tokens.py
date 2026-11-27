"""Génère crates/rusty_ui/src/tokens.rs depuis docs/charte/tokens.json.

La charte impose que toutes les valeurs (couleurs, tailles, rayons…) viennent de
tokens.json : ce script est la seule façon de mettre à jour le module Rust.
Un test de rusty_ui vérifie que tokens.rs correspond toujours au JSON.

Usage : python tools/gen_tokens.py
"""
import json
import pathlib

ROOT = pathlib.Path(__file__).resolve().parent.parent
SRC = ROOT / "docs" / "charte" / "tokens.json"
OUT = ROOT / "crates" / "rusty_ui" / "src" / "tokens.rs"


def ident(name: str) -> str:
    return name.upper().replace("-", "_")


def px(value: str) -> float:
    return float(value.removesuffix("px"))


def main() -> None:
    data = json.loads(SRC.read_text(encoding="utf-8"))
    lines = [
        "//! Valeurs de la charte Rusty Suite, générées depuis `docs/charte/tokens.json`.",
        "//! NE PAS MODIFIER À LA MAIN : lancer `python tools/gen_tokens.py`.",
        "#![allow(dead_code)]",
        "",
        "use egui::Color32;",
        "",
        "// ── Couleurs ─────────────────────────────────────────────────────────────",
    ]
    for tok in data["color"]["tokens"]:
        hexv = tok["value"].lstrip("#")
        r, g, b = (int(hexv[i:i + 2], 16) for i in (0, 2, 4))
        lines.append(f"/// {tok['usage']}")
        lines.append(f"pub const {ident(tok['name'])}: Color32 = Color32::from_rgb({r}, {g}, {b});")

    lines += ["", "// ── Typographie (taille, interligne en points ; graisse CSS) ─────────────"]
    for group in data["type"]["groups"]:
        for st in group["styles"]:
            name = ident(st["name"])
            lines.append(f"/// {st['usage']}")
            lines.append(f"pub const FONT_{name}_SIZE: f32 = {px(st['fontSize'])};")
            lines.append(f"pub const FONT_{name}_LINE: f32 = {px(st['lineHeight'])};")
            lines.append(f"pub const FONT_{name}_WEIGHT: u16 = {st['fontWeight']};")

    for section, prefix in (("spacing", ""), ("radius", ""), ("size", "")):
        lines += ["", f"// ── {section} ─────────────────────────────────────────────────────────"]
        for tok in data[section]["tokens"]:
            lines.append(f"/// {tok['usage']}")
            lines.append(f"pub const {prefix}{ident(tok['name'])}: f32 = {px(tok['value'])};")

    lines += ["", "// ── Ombres (décalage y, flou, opacité du noir) ───────────────────────────"]
    for tok in data["shadow"]["tokens"]:
        # Format "0 8px 24px rgba(0,0,0,0.4)"
        parts = tok["value"].replace("rgba(", " ").replace(")", "").split()
        y, blur = px(parts[1]), px(parts[2])
        alpha = float(parts[3].split(",")[3])
        n = ident(tok["name"])
        lines.append(f"/// {tok['usage']}")
        lines.append(f"pub const {n}_Y: f32 = {y};")
        lines.append(f"pub const {n}_BLUR: f32 = {blur};")
        lines.append(f"pub const {n}_ALPHA: f32 = {alpha};")

    OUT.write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"écrit {OUT.relative_to(ROOT)}")


if __name__ == "__main__":
    main()
