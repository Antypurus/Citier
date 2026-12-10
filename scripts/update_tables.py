#!/usr/bin/env python3
"""Download the latest wago.tools CSV exports for the given DB2 tables.

Files are written to <data-dir>/<major.minor.patch>[suffix]/<Table>.csv, matching the
existing layout (e.g. 12.1.7/ for live, 12.2.0_ptr/ for the PTR).

Examples:
    scripts/update_tables.py SpellName SpellEffect                  # latest live build
    scripts/update_tables.py --product wowxptr JournalEncounter     # latest PTR build
    scripts/update_tables.py --build 12.1.7.71401 Spell             # a specific build
    scripts/update_tables.py -f tables.txt                          # bulk: tables listed in a file

A tables file has one table name per line; blank lines and lines starting with '#' are ignored.
Tables from files and from the command line can be combined.
"""

import argparse
import json
import os
import sys
import tempfile
import urllib.error
import urllib.request
from pathlib import Path

WAGO = "https://wago.tools"
USER_AGENT = "citier-wowdb-updater"

# Folder suffix per wago.tools product. Unlisted products use "_<product>".
PRODUCT_SUFFIX = {
    "wow": "",
    "wowt": "_ptr",
    "wowxptr": "_ptr",
    "wow_beta": "_beta",
}


def http_get(url: str) -> urllib.request.addinfourl:
    request = urllib.request.Request(url, headers={"User-Agent": USER_AGENT})
    return urllib.request.urlopen(request, timeout=120)


def latest_build(product: str) -> str:
    with http_get(f"{WAGO}/api/builds/latest") as response:
        builds = json.load(response)
    if product not in builds:
        sys.exit(f"Unknown product '{product}'. Available: {', '.join(sorted(builds))}")
    return builds[product]["version"]


def download_table(table: str, build: str, out_dir: Path) -> None:
    url = f"{WAGO}/db2/{table}/csv?build={build}"
    with http_get(url) as response:
        content_type = response.headers.get("Content-Type", "")
        if not content_type.startswith("text/csv"):
            raise RuntimeError(f"unexpected response type '{content_type}'")

        # Write to a temp file first so a failed download never clobbers the existing CSV.
        fd, tmp_path = tempfile.mkstemp(dir=out_dir, prefix=f".{table}.", suffix=".tmp")
        try:
            with os.fdopen(fd, "wb") as tmp:
                while chunk := response.read(1 << 20):
                    tmp.write(chunk)
            os.replace(tmp_path, out_dir / f"{table}.csv")
        except BaseException:
            os.unlink(tmp_path)
            raise


def read_tables_file(path: Path) -> list[str]:
    tables = []
    for line in path.read_text().splitlines():
        line = line.strip()
        if line and not line.startswith("#"):
            tables.append(line)
    return tables


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("tables", nargs="*", help="DB2 table names, e.g. SpellName JournalEncounter")
    parser.add_argument("-f", "--tables-file", type=Path, action="append", default=[], help="file listing table names, one per line (can be repeated)")
    parser.add_argument("--product", default="wow", help="wago.tools product: wow (live, default), wowxptr / wowt (PTR), wow_beta, ...")
    parser.add_argument("--build", help="exact build version (default: latest build of --product)")
    parser.add_argument("--data-dir", type=Path, default=Path(__file__).resolve().parent.parent / "data" / "wowdb", help="root data folder (default: data/wowdb in the repo)")
    args = parser.parse_args()

    tables = list(args.tables)
    for tables_file in args.tables_file:
        try:
            tables += read_tables_file(tables_file)
        except OSError as error:
            parser.error(f"cannot read tables file: {error}")
    tables = list(dict.fromkeys(tables))  # drop duplicates, keep order
    if not tables:
        parser.error("no tables given: pass table names and/or --tables-file")

    build = args.build or latest_build(args.product)
    patch = ".".join(build.split(".")[:3])
    suffix = PRODUCT_SUFFIX.get(args.product, f"_{args.product}")
    out_dir = args.data_dir / f"{patch}{suffix}"
    out_dir.mkdir(parents=True, exist_ok=True)

    print(f"Build {build} ({args.product}) -> {out_dir}")

    failed = []
    for table in tables:
        try:
            download_table(table, build, out_dir)
            print(f"  ok      {table}")
        except urllib.error.HTTPError as error:
            body = error.read().decode(errors="replace").strip()
            print(f"  FAILED  {table}: HTTP {error.code} {body}", file=sys.stderr)
            failed.append(table)
        except (urllib.error.URLError, RuntimeError, OSError) as error:
            print(f"  FAILED  {table}: {error}", file=sys.stderr)
            failed.append(table)

    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
