"""Acrescenta a catalog/photos.json os outros ângulos oficiais dos mouses, usados no modo 3D.

uso: python angles.py ../../catalog/photos.json
Cada linha foi conferida olhando as fotos: só entram vistas retas (lado e embaixo), nunca em perspectiva.
Ordem: lado esquerdo, lado direito, embaixo e, quando a foto principal não é de cima, o topo.
Logitech: trechos do nome do arquivo. HyperX: posição na galeria da página do produto.
"""
import html, json, re, sys
from collect import LG_IMG, get

LOGITECH = {
    "g203-lightsync-rgb-gaming-mouse": {c: (f"profile-left-angle-{c}", None, f"bottom-angle-{c}") for c in ("lilac", "blue", "black", "white")},
    "g305-lightspeed-wireless-gaming-mouse": {c: (f"profile-left-angle-{n}", None, f"bottom-angle-{n}") for c, n in (("lilac", "lilac"), ("blue", "blue"), ("black", "black"), ("white", "white"), ("green", "mint"))},
    "g309-lightspeed-gaming-mouse": {c: (f"{c}-gallery-3", f"{c}-gallery-2", f"{c}-gallery-6") for c in ("white", "black")},
    "g403-hero-gaming-mouse": {"black": ("g403-wired-gallery-2-nb", "g403-wired-gallery-4-nb", "g403-wired-gallery-6-nb")},
    "g502-hero-gaming-mouse": {"default": ("profile-left-angle", "profile-right-angle", "bottom-angle")},
    "g703-hero-wireless-gaming-mouse": {"default": ("profile-left-angle", "profile-right-angle", "bottom-angle")},
    "g903-hero-wireless-gaming-mouse": {"default": ("profile-left-angle", "profile-right-angle", "bottom-angle")},
    "pro-x-superlight-wireless-mouse": {"black": ("black-gallery-3", "black-gallery-4", "black-gallery-5", "black-gallery-6")},
    "pro-x2-superlight-wireless-mouse": {c: (f"profile-left-angle-{c}", f"profile-right-angle-{c}", f"bottom-angle-{c}") for c in ("white", "black", "pink")},
    "pro-x3-superstrike-mouse": {"black": ("midnight-black-profile-left", "midnight-black-profile-right", None), "pink": ("magenta-eclipse-profile-left", "magenta-eclipse-profile-right", None)},
}
HYPERX = {
    "Pulsefire Core": {"*": (3, None, None)}, "Pulsefire Haste": {"*": (3, None, 5)}, "Pulsefire Haste 2": {"*": (3, None, 5), "black": (11, None, 13)},
    "Pulsefire Haste 2 Mini": {"*": (3, None, 5)}, "Pulsefire Haste 2 Core Wireless": {"*": (3, None, 5), "black": (12, None, None)}, "Pulsefire Haste 2 Pro": {"*": (12, None, None)},
    "Pulsefire Saga Pro": {"*": (12, None, None)}, "Pulsefire Haste 2 S": {"*": (11, None, None)}, "Pulsefire Fuse": {"*": (9, None, 11)}, "Pulsefire Saga": {"*": (12, None, None)},
    "Pulsefire Haste 3": {"*": (9, None, 11)}, "Pulsefire Haste 3 Pro": {"*": (10, None, 12)},
}

path = sys.argv[1]
data = json.load(open(path))
n = 0
for e in data["photos"]:
    for v in e["variants"]:
        v.pop("views", None)
    slug = e["page"].rsplit("/", 1)[1]
    if e["vendor"] == "logitech" and slug in LOGITECH:
        t = html.unescape(get(e["page"]))
        files = list(dict.fromkeys(re.findall(r"/content/dam/[^\"')\s,\\]+?\.png(?:\.png)?", t)))
        find = lambda k: next((LG_IMG + f for f in files if k and k in f.rsplit("/", 1)[1]), None)
        table = LOGITECH[slug]
    elif e["vendor"] == "hyperx" and e["names"][0] in HYPERX:
        files = [("https:" + u if u.startswith("//") else u) for u in json.loads(get(e["page"] + ".js"))["images"]]
        find = lambda k: None if k is None else files[k] + ("&" if "?" in files[k] else "?") + "width=1200"
        table = HYPERX[e["names"][0]]
    else:
        continue
    for v in e["variants"]:
        row = table.get(v["color"]) or table.get("*") or (table.get("default") if len(e["variants"]) == 1 else None)
        if not row:
            print("sem ângulos:", e["names"][0], v["color"]); continue
        views = {k: find(x) for k, x in zip(("left", "right", "bottom", "top"), row) if x is not None}
        if not views.get("left") or None in views.values():
            print("faltou arquivo:", e["names"][0], v["color"], views); continue
        v["views"] = views
        n += 1
with open(path, "w") as f:
    f.write('{"schema":1,"photos":[\n' + ",\n".join(json.dumps(e, ensure_ascii=False) for e in data["photos"]) + "\n]}\n")
print("variantes com 3D:", n)
