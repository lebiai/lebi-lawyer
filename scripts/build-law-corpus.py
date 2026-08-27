#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
Phase A: Build read-only 法规库 corpus from 知识库/_extracted/**.

Hard requirements (product):
  R1 Fidelity  — store full text; measure article coverage; no silent truncation
  R2 Efficiency — prebuilt SQLite+FTS; no runtime Office parse
  R3 Structure  — laws / articles / relations (has_article, cites_law)
  R4 Process    — reproducible script + JSON report for 台账

Usage (repo root):
  python3 scripts/build-law-corpus.py
  python3 scripts/build-law-corpus.py --source 知识库 --out products/law-hermes/data
"""

from __future__ import annotations

import argparse
import hashlib
import json
import re
import sqlite3
import sys
import zipfile
from collections import defaultdict
from dataclasses import dataclass, field, asdict
from datetime import datetime, timezone
from pathlib import Path

# ---------------------------------------------------------------------------
# Text extraction (full document — R1)
# ---------------------------------------------------------------------------

def extract_docx_text(path: Path) -> str:
    with zipfile.ZipFile(path) as zf:
        xml = zf.read("word/document.xml").decode("utf-8", errors="replace")
    # paragraph breaks
    text = re.sub(r"</w:p>", "\n", xml)
    text = re.sub(r"<w:tab[^/]*/>", "\t", text)
    text = re.sub(r"<w:br[^/]*/>", "\n", text)
    text = re.sub(r"<[^>]+>", "", text)
    text = (
        text.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", '"')
        .replace("&apos;", "'")
    )
    # normalize whitespace but keep structure
    lines = [ln.rstrip() for ln in text.splitlines()]
    # drop pure empty runs of >2
    out: list[str] = []
    empty = 0
    for ln in lines:
        if not ln.strip():
            empty += 1
            if empty <= 2:
                out.append("")
        else:
            empty = 0
            out.append(ln)
    return "\n".join(out).strip()


def extract_doc_text(path: Path) -> str | None:
    """Best-effort .doc via macOS textutil; None if unavailable."""
    import subprocess
    import tempfile

    try:
        with tempfile.NamedTemporaryFile(suffix=".txt", delete=False) as tmp:
            out = Path(tmp.name)
        r = subprocess.run(
            ["textutil", "-convert", "txt", "-output", str(out), str(path)],
            capture_output=True,
            text=True,
            timeout=60,
        )
        if r.returncode != 0:
            return None
        text = out.read_text(encoding="utf-8", errors="replace").strip()
        out.unlink(missing_ok=True)
        return text or None
    except Exception:
        return None


# ---------------------------------------------------------------------------
# Filename / metadata
# ---------------------------------------------------------------------------

FNAME_DATE = re.compile(r"_(\d{8})\.(docx|doc)$", re.I)
DOC_NO = re.compile(r"(法释〔\d{4}〕\d+号|法发〔\d{4}〕\d+号)")
# 《中华人民共和国xxx法》或《xxx条例》等
CITE_LAW = re.compile(
    r"《([^》]{2,40}?(?:法|条例|规定|办法|细则|解释|安排|批复|决定))》"
)

# Article start: 第X条 / 第X条之一
ARTICLE_START = re.compile(
    r"(?m)^(第[零〇一二三四五六七八九十百千万0-9]+条(?:之[零〇一二三四五六七八九十0-9]+)?)\s*"
)


@dataclass
class Article:
    seq: int
    label: str
    content: str


@dataclass
class LawDoc:
    category: str
    title: str
    promulgate_date: str
    doc_number: str
    full_text: str
    source_file: str
    articles: list[Article] = field(default_factory=list)
    preamble: str = ""
    extract_error: str = ""


def parse_filename(name: str) -> tuple[str, str]:
    m = FNAME_DATE.search(name)
    if m:
        date = m.group(1)
        title = name[: m.start()]
        return title, f"{date[:4]}-{date[4:6]}-{date[6:8]}"
    stem = Path(name).stem
    return stem, ""


def split_articles(full_text: str) -> tuple[str, list[Article]]:
    """
    Split on 第×条 at line starts. Everything before first article = preamble
    (title, 通过说明, 目录, etc.) — all preserved (R1).
    """
    matches = list(ARTICLE_START.finditer(full_text))
    if not matches:
        # entire body as one pseudo-article so nothing is dropped
        return "", [Article(seq=0, label="全文", content=full_text)]

    preamble = full_text[: matches[0].start()].strip()
    articles: list[Article] = []
    for i, m in enumerate(matches):
        label = m.group(1)
        start = m.start()
        end = matches[i + 1].start() if i + 1 < len(matches) else len(full_text)
        body = full_text[start:end].strip()
        articles.append(Article(seq=i + 1, label=label, content=body))
    return preamble, articles


def coverage_ratio(full_text: str, preamble: str, articles: list[Article]) -> float:
    """How much of full_text is accounted for by preamble+articles (whitespace-insensitive)."""
    def norm(s: str) -> str:
        return re.sub(r"\s+", "", s)

    n_full = len(norm(full_text))
    if n_full == 0:
        return 1.0
    joined = norm(preamble) + "".join(norm(a.content) for a in articles)
    # joined should equal full if split is partition
    # use min length ratio both ways
    if not joined:
        return 0.0
    # sequence coverage: count chars of full that appear in order in joined is hard;
    # use length ratio of joined vs full (should be ~1.0 for partition)
    return min(len(joined), n_full) / max(len(joined), n_full)


def stable_id(*parts: str) -> str:
    h = hashlib.sha256("||".join(parts).encode("utf-8")).hexdigest()[:24]
    return f"law_{h}"


# ---------------------------------------------------------------------------
# Ingest
# ---------------------------------------------------------------------------

CATEGORY_MAP = {
    "法律": "law",
    "司法解释": "interpretation",
    "监管法规": "regulation",
}


def collect_docs(source_root: Path) -> list[LawDoc]:
    docs: list[LawDoc] = []
    for cn_name, cat in CATEGORY_MAP.items():
        base = source_root / cn_name / "_extracted"
        if not base.is_dir():
            print(f"WARN: missing {base}", file=sys.stderr)
            continue
        for path in sorted(base.rglob("*")):
            if not path.is_file():
                continue
            if path.suffix.lower() not in (".docx", ".doc"):
                continue
            title, date = parse_filename(path.name)
            rel = str(path.relative_to(source_root))
            text = ""
            err = ""
            if path.suffix.lower() == ".docx":
                try:
                    text = extract_docx_text(path)
                except Exception as e:
                    err = f"docx extract: {e}"
            else:
                t = extract_doc_text(path)
                if t is None:
                    err = "doc extract failed (need macOS textutil)"
                else:
                    text = t

            if not text and not err:
                err = "empty text"

            doc_number = ""
            if text:
                m = DOC_NO.search(text[:2000])
                if m:
                    doc_number = m.group(1)

            preamble, articles = ("", [])
            if text:
                preamble, articles = split_articles(text)

            docs.append(
                LawDoc(
                    category=cat,
                    title=title or path.stem,
                    promulgate_date=date,
                    doc_number=doc_number,
                    full_text=text,
                    source_file=rel,
                    articles=articles,
                    preamble=preamble,
                    extract_error=err,
                )
            )
    return docs


def extract_cites(text: str, self_title: str) -> set[str]:
    cites = set()
    for m in CITE_LAW.finditer(text):
        name = m.group(1).strip()
        if name and name not in self_title and len(name) >= 2:
            # normalize common short names later via title match
            cites.add(name)
    return cites


# ---------------------------------------------------------------------------
# SQLite
# ---------------------------------------------------------------------------

SCHEMA = """
PRAGMA journal_mode=OFF;
PRAGMA synchronous=OFF;

CREATE TABLE meta (
  key TEXT PRIMARY KEY,
  value TEXT NOT NULL
);

CREATE TABLE laws (
  id TEXT PRIMARY KEY,
  category TEXT NOT NULL,
  title TEXT NOT NULL,
  promulgate_date TEXT DEFAULT '',
  doc_number TEXT DEFAULT '',
  preamble TEXT NOT NULL DEFAULT '',
  full_text TEXT NOT NULL,
  source_file TEXT NOT NULL,
  article_count INTEGER NOT NULL DEFAULT 0,
  char_count INTEGER NOT NULL DEFAULT 0,
  coverage REAL NOT NULL DEFAULT 0,
  extract_error TEXT DEFAULT ''
);

CREATE TABLE articles (
  id TEXT PRIMARY KEY,
  law_id TEXT NOT NULL REFERENCES laws(id),
  seq INTEGER NOT NULL,
  article_label TEXT NOT NULL,
  content TEXT NOT NULL,
  char_count INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE relations (
  source_id TEXT NOT NULL,
  target_id TEXT NOT NULL,
  relation_type TEXT NOT NULL,
  PRIMARY KEY (source_id, target_id, relation_type)
);

CREATE INDEX idx_laws_category ON laws(category);
CREATE INDEX idx_laws_title ON laws(title);
CREATE INDEX idx_articles_law ON articles(law_id);
CREATE INDEX idx_articles_label ON articles(article_label);
CREATE INDEX idx_rel_src ON relations(source_id);
CREATE INDEX idx_rel_tgt ON relations(target_id);

CREATE VIRTUAL TABLE articles_fts USING fts5(
  law_title,
  article_label,
  content,
  category UNINDEXED,
  law_id UNINDEXED,
  article_id UNINDEXED,
  tokenize='unicode61'
);
"""


def build_db(docs: list[LawDoc], out_db: Path, pack_version: str) -> dict:
    if out_db.exists():
        out_db.unlink()
    out_db.parent.mkdir(parents=True, exist_ok=True)

    conn = sqlite3.connect(str(out_db))
    conn.executescript(SCHEMA)

    title_to_id: dict[str, str] = {}
    report = {
        "pack_version": pack_version,
        "built_at": datetime.now(timezone.utc).isoformat(),
        "counts": {},
        "coverage": {},
        "errors": [],
        "samples": {},
        "relations": {},
    }

    by_cat: dict[str, int] = defaultdict(int)
    total_articles = 0
    coverages: list[float] = []
    low_coverage: list[dict] = []

    law_rows = []
    art_rows = []
    fts_rows = []
    rel_has = []
    cite_pairs: list[tuple[str, str]] = []  # (source_law_id, cited_title_fragment)

    for doc in docs:
        lid = stable_id(doc.category, doc.title, doc.promulgate_date, doc.source_file)
        title_to_id[doc.title] = lid
        # also index without book title punctuation variants
        title_to_id[doc.title.replace(" ", "")] = lid

        cov = coverage_ratio(doc.full_text, doc.preamble, doc.articles) if doc.full_text else 0.0
        coverages.append(cov)
        if cov < 0.98 and doc.full_text:
            low_coverage.append(
                {"title": doc.title, "coverage": round(cov, 4), "file": doc.source_file}
            )

        if doc.extract_error:
            report["errors"].append(
                {"title": doc.title, "file": doc.source_file, "error": doc.extract_error}
            )

        by_cat[doc.category] += 1
        total_articles += len(doc.articles)

        law_rows.append(
            (
                lid,
                doc.category,
                doc.title,
                doc.promulgate_date,
                doc.doc_number,
                doc.preamble,
                doc.full_text,
                doc.source_file,
                len(doc.articles),
                len(doc.full_text),
                cov,
                doc.extract_error,
            )
        )

        for art in doc.articles:
            aid = stable_id(lid, str(art.seq), art.label)
            art_rows.append(
                (aid, lid, art.seq, art.label, art.content, len(art.content))
            )
            fts_rows.append(
                (
                    doc.title,
                    art.label,
                    art.content,
                    doc.category,
                    lid,
                    aid,
                )
            )
            rel_has.append((lid, aid, "law_has_article"))

        # citations from full text (interpretations especially)
        for cite in extract_cites(doc.full_text, doc.title):
            cite_pairs.append((lid, cite))

    conn.executemany(
        """INSERT INTO laws (id, category, title, promulgate_date, doc_number,
           preamble, full_text, source_file, article_count, char_count, coverage, extract_error)
           VALUES (?,?,?,?,?,?,?,?,?,?,?,?)""",
        law_rows,
    )
    conn.executemany(
        """INSERT INTO articles (id, law_id, seq, article_label, content, char_count)
           VALUES (?,?,?,?,?,?)""",
        art_rows,
    )
    conn.executemany(
        """INSERT INTO articles_fts (law_title, article_label, content, category, law_id, article_id)
           VALUES (?,?,?,?,?,?)""",
        fts_rows,
    )
    conn.executemany(
        "INSERT OR IGNORE INTO relations (source_id, target_id, relation_type) VALUES (?,?,?)",
        rel_has,
    )

    # resolve cites_law
    cites_ok = 0
    cites_miss = 0
    # build search list of law titles (prefer category=law)
    law_titles = [(t, i) for t, i in title_to_id.items()]
    # longer titles first for matching
    law_titles_unique = {}
    for t, i in law_titles:
        law_titles_unique[t] = i
    sorted_titles = sorted(law_titles_unique.keys(), key=len, reverse=True)

    cite_rows = []
    for src_id, cite_name in cite_pairs:
        target = None
        # exact
        if cite_name in law_titles_unique:
            target = law_titles_unique[cite_name]
        else:
            for t in sorted_titles:
                if cite_name in t or t in cite_name:
                    # only match laws of reasonable length
                    if len(cite_name) >= 4:
                        target = law_titles_unique[t]
                        break
        if target and target != src_id:
            cite_rows.append((src_id, target, "cites_law"))
            cites_ok += 1
        else:
            cites_miss += 1

    conn.executemany(
        "INSERT OR IGNORE INTO relations (source_id, target_id, relation_type) VALUES (?,?,?)",
        cite_rows,
    )

    meta = {
        "pack_version": pack_version,
        "name": "法规库",
        "source": "国家法律法规数据库_批量下载",
        "built_at": report["built_at"],
        "law_count": len(law_rows),
        "article_count": total_articles,
    }
    for k, v in meta.items():
        conn.execute("INSERT INTO meta (key, value) VALUES (?, ?)", (k, str(v)))

    conn.commit()

    # FTS smoke
    cur = conn.execute(
        "SELECT law_title, article_label, substr(content,1,80) FROM articles_fts WHERE articles_fts MATCH ? LIMIT 3",
        ("违约责任",),
    )
    report["samples"]["fts_违约责任"] = [
        {"law": r[0], "article": r[1], "snippet": r[2]} for r in cur.fetchall()
    ]

    # golden: 公司法 第一条
    cur = conn.execute(
        """SELECT a.article_label, substr(a.content,1,120) FROM articles a
           JOIN laws l ON l.id=a.law_id
           WHERE l.title LIKE '%公司法%' AND a.article_label='第一条' LIMIT 1"""
    )
    row = cur.fetchone()
    report["samples"]["公司法_第一条"] = (
        {"label": row[0], "start": row[1]} if row else None
    )

    cur = conn.execute(
        """SELECT a.article_label, length(a.content) FROM articles a
           JOIN laws l ON l.id=a.law_id
           WHERE l.title LIKE '%民法典%' AND a.article_label LIKE '%五百七十七%' LIMIT 3"""
    )
    report["samples"]["民法典_577候选"] = [
        {"label": r[0], "len": r[1]} for r in cur.fetchall()
    ]

    conn.close()

    report["counts"] = {
        "laws_by_category": dict(by_cat),
        "laws_total": len(law_rows),
        "articles_total": total_articles,
        "relations_has_article": len(rel_has),
        "relations_cites_law": cites_ok,
        "cites_unresolved": cites_miss,
        "extract_errors": len(report["errors"]),
    }
    report["coverage"] = {
        "mean": round(sum(coverages) / len(coverages), 6) if coverages else 0,
        "min": round(min(coverages), 6) if coverages else 0,
        "low_coverage_count": len(low_coverage),
        "low_coverage_examples": low_coverage[:20],
    }
    report["db_path"] = str(out_db)
    report["db_size_bytes"] = out_db.stat().st_size

    # R1 gate
    report["gates"] = {
        "R1_coverage_mean_ge_0.99": report["coverage"]["mean"] >= 0.99,
        "R1_no_empty_success": all(
            d.full_text or d.extract_error for d in docs
        ),
        "R2_db_built": out_db.is_file(),
        "R3_has_article_edges": len(rel_has) == total_articles,
        "R3_has_some_cites": cites_ok > 0,
    }
    report["gates_pass"] = all(report["gates"].values())

    return report


def main() -> int:
    ap = argparse.ArgumentParser(description="Build 法规库 SQLite corpus (Phase A)")
    ap.add_argument(
        "--source",
        type=Path,
        default=Path("知识库"),
        help="Root of 知识库 with category/_extracted",
    )
    ap.add_argument(
        "--out",
        type=Path,
        default=Path("products/law-hermes/data"),
        help="Output directory for law-corpus.sqlite + MANIFEST.json",
    )
    ap.add_argument("--version", default=None, help="pack version string")
    args = ap.parse_args()

    source = args.source.resolve()
    out_dir = args.out.resolve()
    pack_version = args.version or datetime.now(timezone.utc).strftime("v%Y%m%d")

    if not source.is_dir():
        print(f"ERROR: source not found: {source}", file=sys.stderr)
        return 1

    print(f"Collecting from {source} ...")
    docs = collect_docs(source)
    print(f"Collected {len(docs)} documents")
    if not docs:
        print("ERROR: no documents found. Run unzip extract first.", file=sys.stderr)
        return 1

    out_db = out_dir / "law-corpus.sqlite"
    print(f"Building {out_db} ...")
    report = build_db(docs, out_db, pack_version)

    manifest_path = out_dir / "MANIFEST.json"
    manifest_path.write_text(
        json.dumps(report, ensure_ascii=False, indent=2), encoding="utf-8"
    )
    print(json.dumps(report["counts"], ensure_ascii=False, indent=2))
    print("coverage", report["coverage"])
    print("gates", report["gates"])
    print(f"MANIFEST → {manifest_path}")
    print(f"DB size MB: {report['db_size_bytes'] / 1e6:.2f}")

    if not report["gates_pass"]:
        print("FAIL: one or more Phase A gates failed", file=sys.stderr)
        return 2
    print("PASS: Phase A gates ok")
    return 0


if __name__ == "__main__":
    sys.exit(main())
