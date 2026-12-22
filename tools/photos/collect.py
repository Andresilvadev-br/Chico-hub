"""Monta catalog/photos.json a partir das páginas e sitemaps públicos dos fabricantes.

uso: python collect.py ../../catalog/photos.json
Guarda somente endereços oficiais: nenhuma foto é copiada para o repositório. As fotos pertencem aos
fabricantes; o aplicativo as baixa no computador do usuário para mostrar o aparelho que ele tem.
"""
import html, json, re, sys, time, urllib.parse, urllib.request
from concurrent.futures import ThreadPoolExecutor

LG = "https://www.logitechg.com/en-us/shop/p/"
LG_IMG = "https://resource.logitechg.com/w_1200,c_limit,q_auto,f_auto,dpr_1.0/d_transparent.gif"
# Página oficial -> nomes com que o aparelho pode se apresentar (HID++, descritor USB ou catálogo).
LOGITECH = {
    "a50-x-astro-wireless-headset": ["A50 X", "ASTRO A50 X"],
    "g203-lightsync-rgb-gaming-mouse": ["G203", "G203 LIGHTSYNC", "G203 LIGHTSYNC Gaming Mouse"],
    "g213-rgb-gaming-keyboard": ["G213", "G213 Prodigy", "Gaming Keyboard G213"],
    "g305-lightspeed-wireless-gaming-mouse": ["G305", "G305 LIGHTSPEED", "G305 Wireless Gaming Mouse"],
    "g305x-lightspeed-wireless-gaming-mouse": ["G305 X", "G305 X LIGHTSPEED"],
    "g309-lightspeed-gaming-mouse": ["G309", "G309 LIGHTSPEED"],
    "g316-x-75-gaming-keyboard": ["G316 X 75"],
    "g316-x-98-gaming-keyboard": ["G316 X 98", "G316 X"],
    "g325-lightspeed-headset": ["G325", "G325 LIGHTSPEED"],
    "g335-gaming-headset": ["G335"],
    "g403-hero-gaming-mouse": ["G403 HERO", "G403 HERO Gaming Mouse"],
    "g413-se-gaming-keyboard": ["G413 SE"],
    "g413-tkl-se-gaming-keyboard": ["G413 TKL SE"],
    "g432-7-1-surround-sound-gaming-headset": ["G432", "G432 Gaming Headset"],
    "g502-hero-gaming-mouse": ["G502 HERO", "G502 HERO Gaming Mouse"],
    "g502-lightspeed-wireless-gaming-mouse": ["G502 LIGHTSPEED", "G502 LIGHTSPEED Wireless Gaming Mouse", "G502 Hero Wireless"],
    "g512-x-75-gaming-keyboard": ["G512 X 75"],
    "g512-x-98-gaming-keyboard": ["G512 X 98"],
    "g515-tkl-gaming-keyboard": ["G515 TKL"],
    "g515-tkl-wireless-keyboard": ["G515 LIGHTSPEED TKL", "G515 LS TKL"],
    "g535-wireless-headset": ["G535", "G535 LIGHTSPEED", "G535 Wireless Gaming Headset"],
    "g703-hero-wireless-gaming-mouse": ["G703 HERO", "G703 LIGHTSPEED", "G703 LIGHTSPEED Wireless Gaming Mouse w/ HERO"],
    "g705-wireless-gaming-mouse": ["G705", "G705 LIGHTSPEED"],
    "g733-rgb-wireless-headset": ["G733", "G733 LIGHTSPEED", "G733 Gaming Headset"],
    "g903-hero-wireless-gaming-mouse": ["G903 HERO", "G903 LIGHTSPEED", "G903 LIGHTSPEED Wireless Gaming Mouse w/ HERO"],
    "g915-x-mechanical-gaming-keyboard": ["G915 X"],
    "g915-x-wireless-mechanical-gaming-keyboard": ["G915 X LIGHTSPEED", "G915 X LS"],
    "pro-x-2-wireless-headset": ["PRO X 2 LIGHTSPEED", "PRO X 2"],
    "pro-x-60-wireless-keyboard": ["PRO X 60", "PRO X 60 LIGHTSPEED"],
    "pro-x-gaming-headset-blue-voice-mic-tech": ["PRO X Gaming Headset"],
    "pro-x-se-wired-gaming-headset": ["PRO X SE"],
    "pro-x-superlight-wireless-mouse": ["PRO X SUPERLIGHT", "PRO X Wireless"],
    "pro-x-tkl-wireless-keyboard": ["PRO X TKL", "PRO X TKL LIGHTSPEED"],
    "pro-x-wireless-headset": ["PRO X Wireless Gaming Headset"],
    "pro-x2-superlight-wireless-mouse": ["PRO X SUPERLIGHT 2", "PRO X 2 SUPERLIGHT", "PRO X 2"],
    "pro-x3-superstrike-mouse": ["PRO X3 SUPERSTRIKE"],
}
COLORS = {"white": "white", "offwhite": "white", "black": "black", "carbon": "black", "lilac": "lilac", "purple": "lilac", "blue": "blue", "mint": "green", "pink": "pink", "magenta": "pink", "red": "red"}
BUNDLE = re.compile(r"bundle|combo|open.?box|\+|(?<!white )&|grip|tape|cable|keycap|pads?\b|cushion|receiver|dongle|collectible|keychain|opener|carbon texture|chargeplay|wrist rest|stand|charger|case|feet|skates|plate|switch(es)?\b$|refurb|replacement|adapter|earpad|sleeve|bag|shirt|warranty|gift|membrane set|with c0|kit\b", re.I)

# Reprovadas na conferência visual: recorte impossível, acessório no lugar do aparelho ou foto de conjunto.
DROP = {("hyperx", "Cloud Earbuds II"), ("hyperx", "Caster"), ("hyperx", "3D x HOLOSTARS English"), ("attackshark", "X3"), ("attackshark", "G6"), ("attackshark", "G3"), ("attackshark", "X8"), ("atk", "AXE"), ("attackshark", "L30 PRO"), ("atk", "Mercury I")}


# O site da Delux não tem lista de produtos legível por programa: endereços conferidos à mão na página oficial.
DELUX = "https://www.deluxworld.com"
FIXED = [
    {"vendor": "delux", "names": ["M900 Pro", "M900 Pro 8K", "M900", "M900 Pro+", "M900 Ultra"], "page": DELUX + "/en-pro-detail-M900Pro.html", "kind": "mouse", "background": "transparent",
     "variants": [{"color": c, "url": DELUX + urllib.parse.quote("/uploads/admin/image/" + p)} for c, p in (("black", "20240511/M900Pro黑(660X660).png"), ("white", "20240511/M900Pro白(660X660).png"), ("red", "20240511/M900Pro红(660X660).png"))]},
]


def get(url):
    for i in range(3):
        try:
            with urllib.request.urlopen(url, timeout=30) as r:
                return r.read().decode("utf-8", "ignore")
        except Exception as e:
            err = e
            time.sleep(3 * (i + 1))
    print("falhou", url, err, file=sys.stderr)
    return ""


def logitech(slug):
    t = html.unescape(get(LG + slug))
    variants, seen = [], set()
    for p in re.findall(r"/content/dam/[^\"')\s,\\]+?\.png(?:\.png)?", t):
        base = p.rsplit("/", 1)[1].lower()
        if not re.search(r"gallery-?1(?!\d)|gallery-1-|^gallery-2-pro-x-tkl", base) or re.search(r"-gallery-2|in-the-box", base) and "tkl-" not in base:
            continue
        color = next((COLORS[c] for c in re.split(r"[-_.]", base) if c in COLORS), "default")
        if color not in seen:
            seen.add(color)
            variants.append({"color": color, "url": LG_IMG + p})
    return {"vendor": "logitech", "names": LOGITECH[slug], "page": LG + slug, "background": "transparent", "variants": variants} if variants else None


def shop(host):
    sm = get(f"https://{host}/sitemap.xml")
    u = next(x for x in map(html.unescape, re.findall(r"<loc>(.*?)</loc>", sm)) if "sitemap_products_1" in x and not re.search(host + r"/[a-z]{2}(-[a-z]{2})?/", x))
    for b in re.findall(r"<url>(.*?)</url>", get(u), re.S):
        page = re.search(r"<loc>(.*?)</loc>", b).group(1)
        i, t = re.search(r"<image:loc>(.*?)</image:loc>", b), re.search(r"<image:title>(.*?)</image:title>", b)
        if i and t:
            yield html.unescape(html.unescape(t.group(1))).strip(), page, html.unescape(i.group(1))


KIND = re.compile(r"headset|mouse|keyboard|microphone|mic\b|controller|earbuds|webcam", re.I)


def names(vendor, title):
    """Nome comercial a partir do título da loja; `None` quando não há um modelo claro."""
    if vendor == "hyperx":
        n = re.split(r"\s+[–-]\s+", title.replace("HyperX ", ""))[0]
        n = re.sub(r"\s+(Wired |USB )?(Gaming )?(Headset|Mouse|Keyboard|Controller|Microphone).*$", "", n, flags=re.I)
        return [n.strip()]
    if vendor == "attackshark":
        m = re.match(r"ATTACK SHARK\s+([A-Z]{1,2}\d+\s?(?:PRO|MAX|ULTRA|SE|HE|MINI)?\s?(?:MAX|HE)?)\b", title, re.I)
        return [re.sub(r"\s+", " ", re.sub(r"(?<=\d)(PRO|MAX|ULTRA|SE|HE)$", r" \1", m.group(1).strip().upper()))] if m else None
    if vendor in ("atk", "vxe"):
        n = re.sub(r"^(ATK|VXE|VGN)\s+", "", title)
        n = re.split(r"\s+(Series|Gaming|Wireless|Lightweight|eSports|Esports|Hall|Magnetic|Aluminum|Semi|Ergonomic|Mechanical)\b", n)[0]
        return [n.strip()]
    if vendor == "redragon":
        m = re.search(r"\b([KMHGS]\d{3}[A-Z]?(?:-[A-Z]{1,3})?)\b", title)
        return [m.group(1)] if m and len(re.findall(r"\b[KMHGS]\d{3}", title)) == 1 else None


def shopify(host, vendor):
    out = {}
    for title, page, img in shop(host):
        v = "vxe" if vendor == "atk" and re.match("VXE|VGN", title) else vendor
        if BUNDLE.search(title) or not (KIND.search(title) or vendor == "redragon"):
            continue
        n = names(v, title)
        if not n or not n[0]:
            continue
        img += ("&" if "?" in img else "?") + "width=1200"
        kind = next((k for k in ("headset", "mouse", "keyboard", "microphone", "controller", "webcam") if k in title.lower()), None)
        # "White & Pink" é a edição rosa: a cor que não é branco nem preto manda.
        cs = [COLORS[c] for c in re.split(r"\W+", re.sub(r"\b\w+\s+switch", "", title.lower())) if c in COLORS]
        color = next((c for c in cs if c not in ("white", "black")), cs[0] if cs else "default")
        e = out.setdefault((v, n[0].lower()), {"vendor": v, "names": n, "page": page, "kind": kind, "background": "auto", "variants": []})
        if color not in [x["color"] for x in e["variants"]]:
            e["variants"].append({"color": color, "url": img})
    return list(out.values())


if __name__ == "__main__":
    with ThreadPoolExecutor(4) as ex:
        lg = [x for x in ex.map(logitech, LOGITECH) if x]
        rest = [e for r in ex.map(lambda a: shopify(*a), [("hyperx.com", "hyperx"), ("attackshark.com", "attackshark"), ("redragonshop.com", "redragon"), ("www.atk.store", "atk")]) for e in r]
    out = [e for e in lg + rest if (e['vendor'], e['names'][0]) not in DROP]
    for e in out:  # com cores nomeadas, a foto sem cor é só outro ângulo
        if e['vendor'] == 'logitech' and len(e['variants']) > 1:
            e['variants'] = [v for v in e['variants'] if v['color'] != 'default'] + ([v for v in e['variants'] if v['color'] == 'default'] if 'G915' in e['names'][0] else [])
    out += FIXED
    with open(sys.argv[1], "w") as f:
        f.write('{"schema":1,"photos":[\n' + ",\n".join(json.dumps(e, ensure_ascii=False) for e in out) + "\n]}\n")
    from collections import Counter
    print(Counter(e["vendor"] for e in out), "fotos:", sum(len(e["variants"]) for e in out))
    print("sem foto:", set(LOGITECH) - {e["page"].rsplit("/", 1)[1] for e in lg})
