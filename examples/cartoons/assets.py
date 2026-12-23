"""Download the free CC0 sound packs the cartoon audio mixer uses.

Kenney's audio packs (kenney.nl, CC0) are fetched as zips into
`_assets/kenney/<pack>/`, so the mixer can pull jingles, whooshes, pops and
dings by file name. The assets are not committed (see .gitignore); run this once:

    python assets.py               # every pack below
    python assets.py music-jingles # just one

The site hands out its zips through a signed link: the pack page carries a
download id, `download-link/<id>` answers with the real url. This follows that
flow (browser agent, cookies, referer) so no link has to be updated by hand.
"""

from __future__ import annotations

import http.cookiejar
import io
import json
import re
import sys
import urllib.request
import zipfile
from pathlib import Path

PACKS = [
    "music-jingles",    # short musical stings: happy, sad, sneaky, dramatic ...
    "interface-sounds", # clicks, pops, dings, confirms
    "impact-sounds",    # whooshes, thuds, bonks
    "digital-audio",    # glitches, blips, data noises
    "rpg-audio",        # footsteps, coins, magic
    "sci-fi-sounds",    # lasers, warps, beeps
]

DEST = Path(__file__).resolve().parent / "_assets" / "kenney"
UA = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/124.0 Safari/537.36"


def _opener():
    return urllib.request.build_opener(urllib.request.HTTPCookieProcessor(http.cookiejar.CookieJar()))


def _get(op, url: str, referer: str | None = None) -> bytes:
    headers = {"User-Agent": UA}
    if referer:
        headers["Referer"] = referer
    with op.open(urllib.request.Request(url, headers=headers), timeout=120) as r:
        return r.read()


def download(pack: str) -> Path:
    """Fetch and unpack one pack; returns its folder."""
    out = DEST / pack
    if out.is_dir() and any(out.rglob("*.wav")):
        print(f"{pack}: already there ({sum(1 for _ in out.rglob('*.wav'))} wavs)")
        return out
    page_url = f"https://kenney.nl/assets/{pack}"
    op = _opener()
    page = _get(op, page_url).decode("utf-8", "replace")
    m = re.search(r"data-download-id='([^']+)'", page)
    if not m:
        raise SystemExit(f"{pack}: no download id on its page")
    meta = json.loads(_get(op, f"https://kenney.nl/download-link/{m.group(1)}", referer=page_url))
    print(f"{pack}: downloading {meta['url'].split('?')[0]}")
    zipfile.ZipFile(io.BytesIO(_get(op, meta["url"], referer=page_url))).extractall(out)
    print(f"{pack}: {sum(1 for _ in out.rglob('*.wav'))} wavs -> {out}")
    return out


def main():
    for pack in sys.argv[1:] or PACKS:
        download(pack)


if __name__ == "__main__":
    main()
