#!/usr/bin/env python3
import glob, hashlib, json, os, shutil, threading, webbrowser
from http.server import BaseHTTPRequestHandler, HTTPServer
from urllib.parse import parse_qs, urlparse
from PIL import Image
from skin_ops import TYPES, STYLES, auto_cutout_white, trim_alpha, make_knob_circle, classify
from skin_ui import HTML

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), ".."))
OUT_DIR = os.path.join(ROOT, "assets", "hardware_skins")
WORK_DIR = os.path.join(ROOT, "tools", "_skin_work")
os.makedirs(WORK_DIR, exist_ok=True)
ORIG_MAP = {}

def build_index():
    dirs = [os.path.join(ROOT, "docs", "gui element"), os.path.join(ROOT, "assets"), os.path.expanduser("~/Scaricati")]
    seen, items, idx = set(), [], 0
    for d in dirs:
        if not os.path.isdir(d): continue
        for ext in ("*.png", "*.jpg", "*.jpeg", "*.webp"):
            for f in sorted(glob.glob(os.path.join(d, "**", ext), recursive=True)):
                if "_files" in f or "_skin_work" in f or "greg_fet_comp" in f: continue
                try:
                    h = hashlib.sha256(open(f, "rb").read()).hexdigest()[:16]
                    if h in seen: continue
                    im = Image.open(f).convert("RGBA")
                except Exception:
                    continue
                if max(im.size) < 120: continue
                seen.add(h)
                a_min, _ = im.split()[3].getextrema()
                w, hh = im.size
                corners = [im.getpixel((2, 2))[:3], im.getpixel((w-3, 2))[:3], im.getpixel((2, hh-3))[:3], im.getpixel((w-3, hh-3))[:3]]
                needs_cutout = (a_min >= 200 and (sum(sum(c)/3.0 for c in corners) / 4.0) > 215)
                ftype, style, group = classify(im, f, needs_cutout)
                if needs_cutout: im = trim_alpha(auto_cutout_white(im, 38.0))
                idx += 1
                iid = f"it_{idx:03d}"
                ORIG_MAP[iid] = f
                work_png = os.path.join(WORK_DIR, f"{iid}.png")
                im.save(work_png)
                base = os.path.splitext(os.path.basename(f))[0]
                if base.startswith(("Gemini_", "2D_flat_", "Front_view_")):
                    base = f"{ftype}_{style.split('_')[0]}_{idx:03d}"
                items.append({"id": iid, "src": os.path.relpath(f, ROOT) if f.startswith(ROOT) else f, "work": work_png, "type": ftype, "style": style, "group": group, "name": base, "keep": True})
    return items

print("Scansione e scontorno Flood-Fill esterno (~10s)...")
ITEMS = build_index()
print(f"Pronti {len(ITEMS)} asset unici in Skin Studio v2!")

class Handler(BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def do_GET(self):
        u = urlparse(self.path)
        if u.path == "/":
            page = HTML.replace("__DATA__", json.dumps(ITEMS)).replace("__TYPES__", json.dumps(TYPES)).replace("__STYLES__", json.dumps(STYLES))
            self.send_response(200); self.send_header("Content-Type", "text/html; charset=utf-8"); self.end_headers()
            self.wfile.write(page.encode("utf-8"))
        elif u.path.startswith("/img/"):
            p = os.path.join(WORK_DIR, f"{u.path.split('/')[-1]}.png")
            if os.path.exists(p):
                self.send_response(200); self.send_header("Content-Type", "image/png"); self.end_headers()
                self.wfile.write(open(p, "rb").read())
        elif u.path == "/edit":
            qs = parse_qs(u.query)
            iid, op = qs["id"][0], qs["op"][0]
            p = os.path.join(WORK_DIR, f"{iid}.png")
            if op == "reset" and iid in ORIG_MAP:
                im = Image.open(ORIG_MAP[iid]).convert("RGBA")
            else:
                im = Image.open(p).convert("RGBA")
                if op == "cut36": im = trim_alpha(auto_cutout_white(im, 36.0))
                elif op == "cut58": im = trim_alpha(auto_cutout_white(im, 58.0))
                elif op == "circle": im = make_knob_circle(im, 256)
                elif op == "trim": im = trim_alpha(im)
                elif op == "rot90": im = im.rotate(-90, expand=True)
            im.save(p)
            self.send_response(200); self.end_headers(); self.wfile.write(b"ok")
    def do_POST(self):
        if self.path == "/export":
            data = json.loads(self.rfile.read(int(self.headers.get("Content-Length", 0))).decode("utf-8"))
            fmap = {"knob":"knobs","button":"buttons","meter":"meters","panel":"panels","switch":"switches","fader":"faders","jewel":"switches","reel":"reels"}
            manifest, saved, used = {"schema_version": 2, "assets": {}}, 0, set()
            for it in data:
                if not it.get("keep"): continue
                sub = fmap.get(it["type"], "panels")
                base = "".join(c if c.isalnum() or c in "_-" else "_" for c in it["name"]).strip("_") or "asset"
                cname, cidx = f"{base}.png", 2
                while f"{sub}/{cname}" in used:
                    cname = f"{base}_{cidx}.png"; cidx += 1
                used.add(f"{sub}/{cname}")
                dst = os.path.join(OUT_DIR, sub, cname)
                shutil.copyfile(it["work"], dst)
                im = Image.open(dst)
                manifest["assets"][f"{sub}/{cname}"] = {"type": it["type"], "style": it["style"], "width": im.width, "height": im.height, "mode": im.mode}
                saved += 1
            with open(os.path.join(OUT_DIR, "manifest.json"), "w", encoding="utf-8") as f:
                json.dump(manifest, f, indent=2)
            self.send_response(200); self.send_header("Content-Type", "application/json"); self.end_headers()
            self.wfile.write(json.dumps({"saved": saved}).encode("utf-8"))

if __name__ == "__main__":
    srv = HTTPServer(("127.0.0.1", 8765), Handler)
    print("Skin Studio v2 attivo su http://127.0.0.1:8765 (Ctrl+C per chiudere)")
    threading.Timer(0.6, lambda: webbrowser.open("http://127.0.0.1:8765")).start()
    srv.serve_forever()
