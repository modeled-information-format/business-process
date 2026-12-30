#!/usr/bin/env python3
"""Fetch the official schemas of BPMN 2.0.2 and DMN 1.6, and hold files to them.

  uv run python scripts/official_schemas.py <FILE>...

The schemas come from the Object Management Group (OMG), and each must have the checksum below. They are kept in
`.cache/`, not in the repository. After the first run no network is needed. Exit status: 0 all files are valid,
1 a file is not, 2 wrong use, 4 a file or a schema could not be read.
"""
from __future__ import annotations

import argparse
import hashlib
import http.client
import os
import sys
import tempfile
import urllib.request
from pathlib import Path

from lxml import etree

CACHE = Path(__file__).resolve().parent.parent / ".cache" / "official-schemas"
SOURCE = "https://www.omg.org/spec/"
BPMN = "{http://www.omg.org/spec/BPMN/20100524/MODEL}definitions"
DMN = "{https://www.omg.org/spec/DMN/20240513/MODEL/}definitions"
# By the root element of a file: its folder, and its schemas with their checksums. The first one is the main one
SCHEMAS = {
    BPMN: ("bpmn-2.0.2", {
        "BPMN/20100501/BPMN20.xsd": "a07c159cb0594573dd7c97b1370dd116112378f377e43c89a8bf512ac5030705",
        "BPMN/20100501/BPMNDI.xsd": "f0dff1cd559d1514d8ebfc8c646f58402bcaced27ec22e2aa6456c2dcc80b038",
        "BPMN/20100501/DC.xsd": "a2f90e5ad9bb48c6915e4e034b4e27ac838264a1d4f27bfc70dbdfc69351312d",
        "BPMN/20100501/DI.xsd": "8220b179c175572df74e08a51bffabe957867962035cee7b5fee0b6acb4c4498",
        "BPMN/20100501/Semantic.xsd": "c4318842f7d2bbc262d7954c9452c501db16f0868eac0b8732ec5d7fb384d9a7",
    }),
    DMN: ("dmn-1.6", {
        "DMN/20240513/DMN16.xsd": "861483990d3df4c771c16e8516bc36a5120ee2051decc1146fcb18e4f0a4a318",
        "DMN/20230324/DMNDI15.xsd": "6e78fe9621d7360c96609523afef3da5ba4fee6a2ad53ec4cd12d126c7795c50",
        "DMN/20180521/DC.xsd": "9f57b8e99b00163a65dfaf5de2a3e3ea4be041a1bb23228044c50693334d59e6",
        "DMN/20180521/DI.xsd": "73a5908426f12021da85c9cce74ae70db5ddac1ebe9c9d28d8495f34bea60f07",
    }),
}


class Unreadable(Exception):
    """A file or a schema that could not be read. The text ends with what to do."""


def download(address: str) -> bytes:
    with urllib.request.urlopen(address, timeout=60) as answer:
        return answer.read()


def schema_file(folder: Path, path: str, checksum: str, load=download) -> Path:
    """The schema in the cache. It is fetched if it is not there, and refused if it is another one."""
    file = folder / path.rsplit("/", 1)[1]
    if file.is_file() and hashlib.sha256(file.read_bytes()).hexdigest() == checksum:
        return file
    try:
        content = load(SOURCE + path)
    except (OSError, http.client.HTTPException) as error:
        raise Unreadable(f"cannot fetch {SOURCE + path}: {error}\nFix: connect to the network once; the schema is then kept") from error
    if hashlib.sha256(content).hexdigest() != checksum:
        raise Unreadable(f"{SOURCE + path} is not the file that was checked\nFix: compare it with the published "
                         "version, and only then change its checksum in scripts/official_schemas.py")
    try:
        folder.mkdir(parents=True, exist_ok=True)
        # Two runs at once must not see half a file
        with tempfile.TemporaryDirectory(dir=folder) as new:
            (Path(new) / file.name).write_bytes(content)
            os.replace(Path(new) / file.name, file)
    except OSError as error:
        raise Unreadable(f"cannot keep {file}: {error}\nFix: allow writing to {folder}") from error
    return file


def problems(file: Path, cache: Path = CACHE, load=download) -> list[str]:
    """What the official schema has against a file."""
    parser = etree.XMLParser(no_network=True, resolve_entities=False)
    try:
        tree = etree.parse(str(file), parser)
    except (OSError, etree.XMLSyntaxError) as error:
        raise Unreadable(f"cannot read {file}: {error}\nFix: name a file that holds XML") from error
    if tree.getroot().tag not in SCHEMAS:
        raise Unreadable(f"{file} is neither BPMN 2.0 nor DMN 1.6\nFix: name a file that `business-process` has written")
    name, files = SCHEMAS[tree.getroot().tag]
    main, *_ = [schema_file(cache / name, path, checksum, load) for path, checksum in files.items()]
    schema = etree.XMLSchema(etree.parse(str(main), parser))
    schema.validate(tree)
    return [f"{file}:{error.line}: {error.message}" for error in schema.error_log]


def main(arguments: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Hold BPMN 2.0.2 and DMN 1.6 files to the official schemas.")
    parser.add_argument("files", nargs="+", type=Path, metavar="FILE")
    found, unread = [], []
    for file in parser.parse_args(arguments).files:
        try:
            found += problems(file)
        except Unreadable as error:
            unread.append(f"Error: {error}")
    print("\n".join([*found, f"{len(found)} problems"]))
    if unread:
        print("\n".join(unread), file=sys.stderr)
        return 4
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main())
