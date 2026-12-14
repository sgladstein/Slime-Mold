#!/usr/bin/env python3
"""Mechanical checks for the mould game's wiki (wiki/).

    python3 wiki/lint.py            # from the repo root; exit 1 on any error
    python3 wiki/lint.py --base=SHA # also: every page whose source report
                                    # changed since SHA must change too (CI
                                    # does this on PRs via GITHUB_BASE_REF)

Errors (fail): a relative link that does not resolve; a page that
`wiki/index.md` does not link; a `code:` symbol in a page's frontmatter that
no longer appears anywhere under `src/`, `examples/` or the scripts kept in
`Reports/`; a page missing a required frontmatter key; a line under
"Owner's word" that
does not start with a date; `index.md` over 150 lines; `NOW.md` over 100
lines; a `NOW.md` scorecard row with no date in Measured (and, in a pull
request that changes `NOW.md`, one over a week old not marked stale:
`scorecard_current`); a page's Now over 2 KB (a page that was over on 2026-11-17 fails
only when its Now grows: `NOW_OVER`).

With `--base`, a change to the game (`src/`, `assets/`, the play scripts)
that adds no line to `news/whats-new.txt` is an error too, unless a commit
message says why not in a `Nothing-new:` line (`whats_new`, below).

With `--base`, a change under `src/` that touches no `handoff/*.md` file is
an error too, unless a commit message says why in a `No-handoff:` line
(`handoff_kept`, below).

With `--base`, a pull request that adds more than `MEDIA_CAP` of pictures,
films or sound outside `assets/`, or one such file over `MEDIA_FILE_CAP`,
is an error too, unless a commit message says why in a `Big-media:` line
(`media_cap`, below).

A top-level report under `Reports/` that no page cites is an error too,
unless it is listed in `NOT_YET_INGESTED` (reports from before the wiki).
So is a note (.md) inside a report folder that cannot be reached by links
from the folder's parent report or a wiki page, and a folder of notes with
no parent; folders in `PRE_WIKI_FOLDERS` only warn.

Warnings (print only): a page with a Numbers table, a page over 12 KB, an index line
over 200 characters; a page whose `updated` date (or UTC time, such as
2026-11-11T15:30Z) is older than the last commit to one of its `sources`; a
page that links a report its `sources` do not list; a listed pre-wiki report
still uncited.

Why a script and not an LLM pass: these checks are exact and cheap, so a
session runs them before every wiki commit and spends its judgement on the
part a script cannot do (pages that contradict each other or a newer
report). Stdlib only, so it runs anywhere Python 3.8+ does.
"""

import datetime
import os
import re
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
WIKI = os.path.join(ROOT, "wiki")
REQUIRED = ("title", "kind", "status", "updated", "sources")
# Reports that are indexes or records, not sources a page summarises.
NOT_SOURCES = {"README.md", "dead-ends.md", "pages.md"}
# Reports that predate the wiki (2026-11-10) and no page cites yet. They only
# warn. Any report not listed here must be cited by a page, or lint fails:
# the repo is new and will grow, and a wiki that skips new reports goes stale
# without anyone noticing. Remove a name once a page cites it.
NOT_YET_INGESTED = set()  # rts-design-2026-11-10.md: cited by decisions.md since 2026-11-10
# Report folders from before the wiki whose notes are not all reached from
# a cited parent. They only warn. A new folder must have a parent (Reports/
# <folder>.md, or <folder>/README.md cited by a page) that links every note
# in it, so a sub-agent's full notes are always one hop from the wiki.
PRE_WIKI_FOLDERS = {
    "mould-game-2026-11-08",  # archive with its own README; no page cites the README yet
    "new-game-brainstorm-2026-11-07",  # background, linked from Reports/README.md
}
INDEX_CAP = 150
# Size caps, in bytes, since lines vary from 60 to 1,000+ characters (a
# Numbers row is one line): the owner asked whether 300 lines was right
# (2026-11-11 15:16Z), and a 255-line page was then 27 KB, about 7k tokens.
PAGE_CAP = 12_000      # a page past this splits (warning)
NOW_CAP = 2_000        # a page's Now past this is being appended to (error)
FRONT_CAP = 100        # NOW.md, the repo's front page, in lines (error)

# Pages whose Now was over NOW_CAP when the cap became an error (2026-11-17,
# the plan's housekeeping: "make the 2 KB cap on a wiki page's Now a
# failure"), with its size in bytes that day. Twelve pages were over, the
# worst 8 times, so a plain error would have turned every pull request red
# until other lanes rewrote their pages. Instead a listed page fails only
# if its Now grows past the size here, and anything unlisted fails at the
# cap: no Now can get longer, and each rewrite takes its line out. Lower a
# number when you shorten a page; delete the line once it is under the cap.
NOW_OVER = {
    "wiki/model/growth.md": 4_500,
    "wiki/model/sensors.md": 3_100,
    "wiki/world/larder.md": 16_900,
    "wiki/world/maps.md": 3_300,
    "wiki/world/mould-tiers.md": 3_100,
    "wiki/world/planets.md": 9_200,
    "wiki/world/plants.md": 5_000,
    "wiki/world/player-ai.md": 5_500,
    "wiki/world/run.md": 8_200,
    "wiki/world/squad-toolkit.md": 10_000,
    "wiki/world/world-camera.md": 10_100,
}

# What counts as the game for the "what is new" rule: a change under one of
# these can change what the player sees or does. Tests cannot.
GAME_PATHS = ("src/", "assets/", "play.cmd", "play.ps1")
NEWS = "news/whats-new.txt"
NO_NEWS = "Nothing-new:"
# The size cap on a pull request's films and stills (job 5 of the Engine
# and tools lane, Scott's 19:07Z OK on 2026-11-17: "a size cap per pull
# request in CI"; the clone was 1.2 GB then, 1.6 GB of history on 11-20,
# most of it gifs and mp4s from before 11-15). The 60 PRs merged before
# 2026-11-20 21:00Z added at most 10.1 MB (#563) and no file over 1.8 MB;
# the old 7 to 9 MB gifs are what the caps stop. In bytes.
MEDIA = (".gif", ".mp4", ".webm", ".mov", ".png", ".jpg", ".jpeg", ".webp", ".wav", ".ogg", ".mp3")
MEDIA_CAP = 12 * 1024 * 1024
MEDIA_FILE_CAP = 3 * 1024 * 1024
BIG_MEDIA = "Big-media:"
# The handoff rule (the plan of 2026-11-27, "A handoff in every PR": from
# 11-25 to 11-27 two projects changed this repo and no lane's handoff said
# so, so the threads after them had to rebuild the state from commits).
HANDOFF_DIR = "handoff/"
NO_HANDOFF = "No-handoff:"
# The difficulty ledger (Scott's card 3, 2026-12-10 21:32Z, "Land as they
# pass, with numbers"): a change to one of these files can move how hard
# the run is, so its pull request adds a ledger row whose bot column reads
# "before -> after" with numbers on both sides, or a commit says why not.
# engine.wgsl counts whole: a script cannot tell an Enemy pass from a look
# pass, so a look-only shader change writes its `No-difficulty:` line.
DIFFICULTY_FILES = ("src/mould/run.rs", "src/mould/route.rs", "src/mould/tiers.rs",
                    "src/mould/guns.rs", "src/mould/turrets.rs", "src/gpu/engine.wgsl")
LEDGER = "news/difficulty-ledger.md"
NO_DIFFICULTY = "No-difficulty:"
LEDGER_BOT = re.compile(r"\d.*->.*\d")
# NOW.md's scorecard (the 12-10 roadmap, Engine's week-2 job): "Every row
# carries the date and source of its number. A row older than a week is
# re-measured or marked stale." `scorecard_current` checks it.
SCORECARD_DAYS = 7
SCORE_DATE = re.compile(r"\b(?:(20\d\d)-)?(\d{1,2})-(\d{2})\b")
INDEX_LINE_CAP = 200   # one index line is one sentence (warning)
STATUSES = {"current", "open", "decided", "paused", "retired"}

LINK = re.compile(r"\[[^\]]*\]\(([^)\s]+)\)")


def pages():
    for d, _, fs in os.walk(WIKI):
        for f in sorted(fs):
            if f.endswith(".md") and not f.startswith("_"):
                yield os.path.join(d, f)


def frontmatter(text):
    """The `---` block as a dict. `sources:` and `code:` are YAML block
    lists, one `  - entry` a line (inline `[a, b]` still parses, so lint can
    report it); the key `_inline` lists keys written inline."""
    if not text.startswith("---\n"):
        return {}
    end = text.find("\n---\n", 4)
    if end < 0:
        return {}
    out = {"_inline": []}
    key = None
    for line in text[4:end].splitlines():
        if line.startswith("  - ") and key is not None:
            if not isinstance(out.get(key), list):
                out[key] = []
            out[key].append(line[4:].strip().strip("`"))
            continue
        if ":" not in line or line.startswith(" "):
            continue
        k, v = line.split(":", 1)
        key = k.strip()
        v = v.strip()
        if v.startswith("[") and v.endswith("]"):
            v = [x.strip().strip("`") for x in v[1:-1].split(",") if x.strip()]
            out["_inline"].append(key)
        out[key] = v
    return out


def sections(text):
    """(heading, lines) for each `## ` section."""
    out, name, rows = [], None, []
    for line in text.splitlines():
        if line.startswith("## "):
            if name:
                out.append((name, rows))
            name, rows = line[3:].strip(), []
        elif name:
            rows.append(line)
    if name:
        out.append((name, rows))
    return out


def last_commit_date(path):
    """The last commit to `path` as a UTC `YYYY-MM-DDTHH:MMZ` string."""
    try:
        r = subprocess.run(
            ["git", "log", "-1", "--date=format-local:%Y-%m-%dT%H:%MZ",
             "--format=%cd", "--", path],
            env=dict(os.environ, TZ="UTC"),
            cwd=ROOT, capture_output=True, text=True, check=False)
        return r.stdout.strip() or None
    except OSError:
        return None


def code_corpus():
    text = []
    for top in ("src", "examples"):
        for d, _, fs in os.walk(os.path.join(ROOT, top)):
            for f in fs:
                if f.endswith(".rs"):
                    with open(os.path.join(d, f), encoding="utf-8") as h:
                        text.append(h.read())
    for d, _, fs in os.walk(os.path.join(ROOT, "Reports")):
        for f in fs:
            if f.endswith((".py", ".sh")):
                with open(os.path.join(d, f), encoding="utf-8", errors="replace") as h:
                    text.append(h.read())
    return "\n".join(text)


def git(*args):
    r = subprocess.run(["git", *args], cwd=ROOT, capture_output=True, text=True, check=False)
    return r.stdout if r.returncode == 0 else ""


def is_game(path):
    """A file whose change can change what the player sees or does."""
    if not path.startswith(GAME_PATHS):
        return False
    name = os.path.basename(path)
    return not (name == "tests.rs" or name.endswith("_tests.rs") or "/tests/" in path)


def whats_new(base):
    """The "what is new" rule (the plan of 2026-11-17, rule 4: "Every change
    Scott can see or feel adds one line to the game's 'what is new' list").

    A script cannot tell whether a change shows in play, so the rule is: a
    change to the game's files adds a line to news/whats-new.txt, or one of
    its commit messages has a line `Nothing-new: <why>` (a refactor, a
    tool, a fix to a test). That makes saying "nothing changed for the
    player" a written choice a reviewer can see, not a default.

    Checked one pull request at a time. On a pull request's own CI and on a
    branch that is the whole of base...HEAD. On the merge queue's candidate
    (ci.yml passes the main it was built on) it is each "Merge pull request
    #N" commit the queue made, so a batch cannot hide one request's missing
    line behind another's.
    """
    errors = []
    for what, lo, hi, span in units_of(base):
        files = [f for f in git("diff", "--name-only", span).split("\n") if f]
        game = [f for f in files if is_game(f)]
        if not game:
            continue
        added = [l[1:].strip() for l in git("diff", "-U0", span, "--", NEWS).splitlines()
                 if l.startswith("+") and not l.startswith("+++")]
        if any(l and not l.startswith("#") for l in added):
            continue
        why = [l.strip() for l in git("log", "--format=%B", f"{lo}..{hi}").splitlines()
               if l.strip().startswith(NO_NEWS) and len(l.strip()) > len(NO_NEWS) + 8]
        if why:
            print(f"note: {what} changes the game and adds no \"what is new\" line: {why[0]}")
            continue
        errors.append(f"{what} changes the game ({game[0]}"
                      + (f" and {len(game) - 1} more" if len(game) > 1 else "")
                      + f") and adds no line to {NEWS}. Add one line at the bottom saying what "
                      "the player will see and how to try it. If nothing the player sees or does "
                      f"changed, say why in a commit message line: `{NO_NEWS} <why>`")
    return errors


def handoff_kept(base):
    """The handoff rule (`HANDOFF_DIR`): a pull request that changes `src/`
    changes a `handoff/*.md` file too (the lane's state, open branch, next
    step: CLAUDE.md, "Keep handoff/<your-lane>.md current"), or one of its
    commit messages says why not in a line `No-handoff: <why>` (a one-line
    fix the lane's handoff already covers). One pull request at a time, as
    `whats_new`."""
    errors = []
    for what, lo, hi, span in units_of(base):
        files = [f for f in git("diff", "--name-only", span).split("\n") if f]
        code = [f for f in files if f.startswith("src/")]
        if not code or any(f.startswith(HANDOFF_DIR) and f.endswith(".md") for f in files):
            continue
        why = [l.strip() for l in git("log", "--format=%B", f"{lo}..{hi}").splitlines()
               if l.strip().startswith(NO_HANDOFF) and len(l.strip()) > len(NO_HANDOFF) + 8]
        if why:
            print(f"note: {what} changes src/ and no handoff: {why[0]}")
            continue
        errors.append(f"{what} changes src/ ({code[0]}"
                      + (f" and {len(code) - 1} more" if len(code) > 1 else "")
                      + f") and no {HANDOFF_DIR}*.md file. Say in your lane's handoff what changed, "
                      f"the open branch and the next step, or say why not in a commit message line: "
                      f"`{NO_HANDOFF} <why>`")
    return errors


def ledger_kept(base):
    """The difficulty-ledger rule (`DIFFICULTY_FILES`): a pull request that
    changes one of those files adds a row to news/difficulty-ledger.md whose
    sixth column (`bot 1-3 before -> after`) has "->" with a number on each
    side, or one of its commit messages says why not in a line
    `No-difficulty: <why>` (a refactor, a look-only shader pass, a fix that
    changes no outcome). One pull request at a time, as `whats_new`."""
    errors = []
    for what, lo, hi, span in units_of(base):
        files = [f for f in git("diff", "--name-only", span).split("\n") if f]
        hit = [f for f in files if f in DIFFICULTY_FILES]
        if not hit:
            continue
        rows = [l[1:].strip() for l in git("diff", "-U0", span, "--", LEDGER).splitlines()
                if l.startswith("+|") and not l.startswith("+++")]
        cells = [[c.strip() for c in r.strip("|").split("|")] for r in rows]
        good = [c for c in cells if len(c) >= 6 and LEDGER_BOT.search(c[5])]
        if good:
            continue
        why = [l.strip() for l in git("log", "--format=%B", f"{lo}..{hi}").splitlines()
               if l.strip().startswith(NO_DIFFICULTY) and len(l.strip()) > len(NO_DIFFICULTY) + 8]
        if why:
            print(f"note: {what} changes a difficulty file and adds no ledger row: {why[0]}")
            continue
        bad = f" (its row's bot column, `{cells[0][5] if cells and len(cells[0]) >= 6 else ''}`, "\
              "needs `before -> after` with numbers on both sides)" if cells else ""
        errors.append(f"{what} changes {hit[0]}"
                      + (f" and {len(hit) - 1} more difficulty file(s)" if len(hit) > 1 else "")
                      + f" and adds no complete row to {LEDGER}{bad}. Add a row with the run bot's steps 1-3 "
                      "numbers before and after (the ledger's header says how), or, if no outcome "
                      f"changes, say why in a commit message line: `{NO_DIFFICULTY} <why>`")
    return errors


def scorecard_rows(text):
    """NOW.md's `## Scorecard` table as (test, measured) cells, header and
    rule rows left out."""
    rows, inside, cols = [], False, None
    for line in text.splitlines():
        if line.startswith("## "):
            inside = line.strip() == "## Scorecard"
            continue
        if not inside or not line.startswith("|"):
            continue
        cells = [c.strip() for c in line.strip().strip("|").split("|")]
        if cols is None:
            cols = [c.lower() for c in cells]
            continue
        if set("".join(cells)) <= set("-: "):
            continue
        at = cols.index("measured") if "measured" in cols else None
        rows.append((cells[0], cells[at] if at is not None and at < len(cells) else ""))
    return rows


def scorecard_age(measured, ref):
    """The newest date in a Measured cell, in days before `ref` (a
    datetime.date), or None for no date. `12-11` takes ref's year, or the
    year before when that would fall after ref."""
    best = None
    for y, m, d in SCORE_DATE.findall(measured):
        try:
            when = datetime.date(int(y) if y else ref.year, int(m), int(d))
        except ValueError:
            continue
        if not y and when > ref:
            when = when.replace(year=when.year - 1)
        best = when if best is None or when > best else best
    return None if best is None else (ref - best).days


def scorecard_current(base):
    """NOW.md's scorecard rule: every row's Measured cell has a date, and a
    row over `SCORECARD_DAYS` old says "stale" there. A row with no date is
    always an error. An old row is an error only in a pull request that
    changes NOW.md, judged on the date of its last commit, so whoever edits
    the page keeps it true and nobody else's change fails as the days pass;
    otherwise it is a warning, judged on today."""
    front = os.path.join(ROOT, "NOW.md")
    if not os.path.exists(front):
        return [], []
    with open(front, encoding="utf-8") as h:
        rows = scorecard_rows(h.read())
    edits = False
    ref = datetime.datetime.now(datetime.timezone.utc).date()
    if base:
        edits = "NOW.md" in git("diff", "--name-only", f"{base}...HEAD").split()
        stamp = git("log", "-1", "--format=%cs", "HEAD").strip()
        if edits and stamp:
            ref = datetime.date.fromisoformat(stamp)
    errors, warnings = [], []
    for test, measured in rows:
        name = test.split(".")[0] if test[:1].isdigit() else test[:40]
        age = scorecard_age(measured, ref)
        if age is None:
            errors.append(f"NOW.md: scorecard row {name} has no date in Measured "
                          f"(`{measured[:40]}`); give the day its number was measured")
        elif age > SCORECARD_DAYS and "stale" not in measured.lower():
            msg = (f"NOW.md: scorecard row {name} was measured {age} days before {ref}; "
                   "re-measure it or add \"stale\" to its Measured cell")
            (errors if edits else warnings).append(msg)
    return errors, warnings


def units_of(base):
    """The pull requests in base..HEAD, as (what, lo, hi, span): each
    "Merge pull request #N" commit the merge queue made, or else the whole
    branch as one (`whats_new`)."""
    units = []
    for line in git("log", "--first-parent", "--format=%H %s", f"{base}..HEAD").splitlines():
        sha, _, subject = line.partition(" ")
        if subject.startswith("Merge pull request #"):
            units.append((subject.split(" from ")[0][len("Merge "):], f"{sha}^1", f"{sha}^2", f"{sha}^1...{sha}"))
    return units or [("this change", base, "HEAD", f"{base}...HEAD")]


def media_cap(base):
    """The films-and-stills cap (`MEDIA_CAP`, `MEDIA_FILE_CAP`), one pull
    request at a time as `whats_new` does. A file counts at its size in the
    pull request's head, added or changed, outside `assets/` (the game's
    own pictures and sounds). Clip a film shorter or smaller, use mp4 over
    gif, or say why it must be big in a commit line `Big-media: <why>`."""
    errors = []
    for what, lo, hi, span in units_of(base):
        files = [f for f in git("diff", "--name-only", "--diff-filter=AM", span).split("\n")
                 if f and f.lower().endswith(MEDIA) and not f.startswith("assets/")]
        if not files:
            continue
        sizes = []
        for f in files:
            n = git("cat-file", "-s", f"{hi}:{f}").strip()
            sizes.append((int(n) if n.isdigit() else 0, f))
        total = sum(n for n, _ in sizes)
        big = [(n, f) for n, f in sizes if n > MEDIA_FILE_CAP]
        if total <= MEDIA_CAP and not big:
            continue
        why = [l.strip() for l in git("log", "--format=%B", f"{lo}..{hi}").splitlines()
               if l.strip().startswith(BIG_MEDIA) and len(l.strip()) > len(BIG_MEDIA) + 8]
        if why:
            print(f"note: {what} adds {total / 2**20:.1f} MB of pictures and films: {why[0]}")
            continue
        mb = lambda n: f"{n / 2**20:.1f} MB"
        detail = f"{mb(total)} in {len(sizes)} files (the cap is {mb(MEDIA_CAP)})" if total > MEDIA_CAP else \
            f"{big[0][1]} at {mb(big[0][0])} (the cap is {mb(MEDIA_FILE_CAP)} a file)"
        errors.append(f"{what} adds {detail}. Make the clips shorter or smaller (mp4, not gif), "
                      f"or say why they must be big in a commit message line: `{BIG_MEDIA} <why>`")
    return errors


def main():
    errors, warnings = [], []
    corpus = code_corpus()
    all_pages = list(pages())
    index = os.path.join(WIKI, "index.md")
    linked_from_index = set()
    cited = set()

    for p in all_pages:
        rel = os.path.relpath(p, ROOT)
        with open(p, encoding="utf-8") as h:
            text = h.read()
        # Links (code spans and fenced blocks are not links).
        body = re.sub(r"```.*?```", "", text, flags=re.S)
        body = re.sub(r"`[^`\n]*`", "", body)
        for target in LINK.findall(body):
            if re.match(r"[a-z]+:", target) or target.startswith("#"):
                continue
            path = target.split("#", 1)[0]
            full = os.path.normpath(os.path.join(os.path.dirname(p), path))
            if not os.path.exists(full):
                errors.append(f"{rel}: broken link {target}")
                continue
            if p == index:
                linked_from_index.add(full)
            if full.startswith(os.path.join(ROOT, "Reports")):
                cited.add(full)

        if p in (index, os.path.join(WIKI, "README.md")):
            continue
        fm = frontmatter(text)
        for k in REQUIRED:
            if k not in fm:
                errors.append(f"{rel}: frontmatter has no `{k}`")
        # Merge-friendly frontmatter (integration thread with the technical
        # lead, 2026-11-12 21:35Z): `updated` carried minutes and `sources:`
        # was one line, so any two PRs touching a page conflicted there, and
        # green PRs waited a CI cycle each (#143 three times). A date-only
        # `updated` and sorted one-per-line lists merge cleanly; the
        # same-commit rule below still catches a page left behind its source,
        # which the same-day time check used to.
        upd = fm.get("updated", "")
        if upd and not re.fullmatch(r"\d{4}-\d{2}-\d{2}", upd):
            errors.append(f"{rel}: `updated: {upd}` must be a date, YYYY-MM-DD")
        for k in ("sources", "code"):
            if k in fm.get("_inline", []):
                errors.append(f"{rel}: `{k}:` must be a block list, one `  - entry` a line")
            v = fm.get(k)
            if isinstance(v, list) and v != sorted(v):
                errors.append(f"{rel}: `{k}:` entries must be sorted")
        for sym in fm.get("code", []) or []:
            name = re.split(r"::|\.", sym)[-1]
            if not re.search(r"\b" + re.escape(name) + r"\b", corpus):
                errors.append(f"{rel}: code symbol `{sym}` not found in src/ or examples/")
        for section, rows in sections(text):
            if section == "Numbers":
                # Owner's card, 2026-11-11 15:28Z: short pages, the numbers
                # stay in the reports. A warning while open PRs still add one.
                warnings.append(f"{rel}: has a Numbers table; pages keep numbers in their "
                                "reports (wiki/README.md rule 2)")
            if section == "Owner's word":
                for r in rows:
                    if r.startswith("- ") and not re.match(r"- (\*\*)?(20\d\d-\d\d-\d\d|None)", r):
                        errors.append(f"{rel}: owner quote without a date: {r[:60]}")
        if fm.get("status") and fm["status"] not in STATUSES:
            errors.append(f"{rel}: status `{fm['status']}` is not one of {sorted(STATUSES)}")
        # The decision logs only grow; they split by subject, not by this cap.
        if len(text.encode()) > PAGE_CAP and not os.path.basename(p).startswith("decisions"):
            warnings.append(f"{rel}: {len(text.encode()) // 1000} KB, over the "
                            f"{PAGE_CAP // 1000} KB cap; split it (wiki/README.md, *Growth*)")
        for section, rows in sections(text):
            size = len("\n".join(rows).strip().encode())
            if section == "Now" and size > NOW_OVER.get(rel, NOW_CAP):
                was = f" (it was over on 2026-11-17 and may not grow past {NOW_OVER[rel]} bytes)" if rel in NOW_OVER else ""
                errors.append(f"{rel}: Now is {size // 100 / 10} KB, over {NOW_CAP // 1000} KB{was}; "
                                "rewrite it short and move detail to a section or sub-page")
        updated = fm.get("updated")
        for s in fm.get("sources", []) or []:
            sp = os.path.normpath(os.path.join(ROOT, s))
            if not os.path.exists(sp):
                errors.append(f"{rel}: source {s} does not exist")
                continue
            cited.add(sp)
            d = last_commit_date(sp)
            # `updated` may be a date or a UTC time (2026-11-11T15:30Z). A
            # date compares by day, so a source changed later the same day
            # does not warn; on a busy day write the time (added 2026-11-11,
            # when ten reports a day made the day check miss same-day edits).
            if updated and d and d[:len(updated)] > updated:
                warnings.append(f"{rel}: updated {updated}, but {s} changed {d[:len(updated)]}")
        # A report linked in the body but missing from `sources:` escapes
        # the check above, so the page can go stale without a warning.
        # decisions.md is a log of rulings whose links are pointers, not a
        # summary of those reports, so it is left out.
        srcs = {os.path.normpath(os.path.join(ROOT, s)) for s in fm.get("sources", []) or []}
        for target in sorted(set(LINK.findall(body))) if not os.path.basename(p).startswith("decisions") else []:
            path = os.path.normpath(os.path.join(os.path.dirname(p), target.split("#", 1)[0]))
            if os.path.dirname(path) == os.path.join(ROOT, "Reports") and path.endswith(".md") \
                    and os.path.basename(path) not in NOT_SOURCES and path not in srcs \
                    and os.path.exists(path):
                warnings.append(f"{rel}: links {os.path.relpath(path, ROOT)} but `sources:` does not list it")

    for p in all_pages:
        if p in (index,):
            continue
        if p not in linked_from_index:
            errors.append(f"{os.path.relpath(p, ROOT)}: not linked from wiki/index.md")

    with open(index, encoding="utf-8") as h:
        n = sum(1 for _ in h)
    with open(index, encoding="utf-8") as h:
        for i, line in enumerate(h, 1):
            if line.startswith("- [") and len(line.rstrip()) > INDEX_LINE_CAP:
                warnings.append(f"wiki/index.md:{i}: {len(line.rstrip())} characters, over "
                                f"{INDEX_LINE_CAP}; one sentence an entry")
    if n > INDEX_CAP:
        errors.append(f"wiki/index.md: {n} lines, over the {INDEX_CAP}-line cap; "
                      "split it per folder (wiki/README.md, *Growth*)")

    # NOW.md is the repo's front page since 2026-11-17 (the Direction
    # lane's): one screen, so it is read. Until that day HANDOFF.md was the
    # front page and every dish, tool and mechanism page had to be linked
    # from it; that rule is retired with it (the plan's housekeeping), so
    # Direction can archive HANDOFF.md. The index still must link every page.
    front = os.path.join(ROOT, "NOW.md")
    if os.path.exists(front):
        with open(front, encoding="utf-8") as h:
            n = sum(1 for _ in h)
        if n > FRONT_CAP:
            errors.append(f"NOW.md: {n} lines, over the {FRONT_CAP}-line cap; it is the front "
                          "page, so move detail to a lane's handoff or a wiki page")

    reports = os.path.join(ROOT, "Reports")
    for f in sorted(os.listdir(reports)):
        full = os.path.join(reports, f)
        if f.endswith(".md") and f not in NOT_SOURCES and full not in cited:
            if f in NOT_YET_INGESTED:
                warnings.append(f"Reports/{f}: no wiki page cites it yet (predates the wiki)")
            else:
                errors.append(f"Reports/{f}: new report that no wiki page cites; ingest it")

    # Notes inside report folders (a sub-agent's full notes, a brainstorm, a
    # review). They are not each ingested: the parent report summarises them
    # and a page cites the parent. Lint checks they are reachable: every .md
    # in Reports/<folder>/ is linked, directly or through notes the parent
    # links, from the parent or a wiki page (a link to a sub-folder covers
    # what is in it). Owner's question, 2026-11-10 18:48Z.
    for d in sorted(os.listdir(reports)):
        folder = os.path.join(reports, d)
        if not os.path.isdir(folder):
            continue
        notes = []
        for dirpath, _, files in os.walk(folder):
            notes += [os.path.join(dirpath, f) for f in files if f.endswith(".md")]
        if not notes:
            continue
        top, readme = folder + ".md", os.path.join(folder, "README.md")
        parent = top if os.path.exists(top) else readme if os.path.exists(readme) else None
        say = warnings.append if d in PRE_WIKI_FOLDERS else errors.append
        if parent is None:
            say(f"Reports/{d}/: notes but no parent report (Reports/{d}.md or {d}/README.md)")
            continue
        if parent == readme and readme not in cited:
            say(f"Reports/{d}/README.md: no wiki page cites it")
        reached, covered = set(), set()
        todo = [parent] + sorted(cited & set(notes))
        while todo:
            f = todo.pop()
            if f in reached:
                continue
            reached.add(f)
            with open(f, encoding="utf-8", errors="ignore") as h:
                for target in LINK.findall(h.read()):
                    if re.match(r"[a-z]+:", target) or target.startswith("#"):
                        continue
                    full = os.path.normpath(os.path.join(os.path.dirname(f), target.split("#", 1)[0]))
                    if full in notes:
                        todo.append(full)
                    elif os.path.isdir(full) and full.startswith(folder + os.sep):
                        covered.add(full.rstrip(os.sep))
        missing = []
        for n in notes:
            if n == parent:
                continue
            if n not in reached and not any(n.startswith(c + os.sep) for c in covered):
                missing.append(n)
        if missing:
            say(f"Reports/{d}/: {len(missing)} note(s) no parent or page links, e.g. "
                f"{os.path.relpath(missing[0], ROOT)}")

    # Same-commit rule (README rule 9), enforced on a PR: a report the PR
    # changes must come with a change to every page that lists it in
    # `sources:`. The age warnings above never failed CI, and on 2026-11-11
    # four pages had drifted behind reports changed hours earlier; the owner
    # asked how to stop that recurring (15:18Z). A change that leaves a page
    # true still bumps its `updated`, which says someone checked.
    base = next((a.split("=", 1)[1] for a in sys.argv[1:] if a.startswith("--base=")), None)
    # In CI, GitHub Actions sets GITHUB_BASE_REF on pull requests, and the
    # lint step checks out full history, so the check runs there without a
    # workflow change (one would make every wiki PR run the build jobs).
    if base is None and os.environ.get("GITHUB_BASE_REF"):
        base = "origin/" + os.environ["GITHUB_BASE_REF"]
    if base:
        r = subprocess.run(["git", "diff", "--name-only", base + "...HEAD"],
                           cwd=ROOT, capture_output=True, text=True, check=False)
        changed = {os.path.normpath(os.path.join(ROOT, f)) for f in r.stdout.split()}
        for p in all_pages:
            if p in changed:
                continue
            with open(p, encoding="utf-8") as h:
                fm = frontmatter(h.read())
            for s in fm.get("sources", []) or []:
                sp = os.path.normpath(os.path.join(ROOT, s))
                if sp in changed and sp.startswith(os.path.join(ROOT, "Reports")):
                    errors.append(f"{os.path.relpath(p, ROOT)}: this PR changes {s}, a source "
                                  "of this page, but not the page; ingest it, or bump `updated` "
                                  "if the page is still true")

    if base:
        errors += whats_new(base)
        errors += media_cap(base)
        errors += handoff_kept(base)
        errors += ledger_kept(base)
    e, w = scorecard_current(base)
    errors += e
    warnings += w

    for w in warnings:
        print("warning:", w)
    for e in errors:
        print("error:", e)
    print(f"{len(all_pages)} pages, {len(errors)} errors, {len(warnings)} warnings")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
