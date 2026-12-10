#!/usr/bin/env python3
"""Merge unit lanes' tutorial/<unit>/core_requests.json into the shared tutorial files.

Owner: L-tutorial-core. Format: tutorial/schema/core_requests.schema.json; guide:
docs/plans/l-tutorial-core.md §6. Standard library only.

  python3 tutorial/schema/tools/merge_core_requests.py [--root DIR] [--into DIR] [--check] [UNIT ...]

--root DIR  repository whose tutorial/u*/core_requests.json are read (default: this repository);
            e.g. --root /mnt/c/code/BioNet-tut-u12 merges straight from a unit lane's copy.
--into DIR  repository whose shared files are updated (default: this repository).
--check     dry run: print the changes, write nothing, exit 1 if anything would change.
UNIT        restrict to these unit folders (e.g. u02_idealized_neurons).

All operations are idempotent: running the merge twice changes nothing the second time.
The checker (cargo nextest run -p bionet-tutorial-check) must pass after a merge.
"""
import argparse
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.abspath(os.path.join(HERE, '..', '..', '..'))


def dump(o, ind=0, width=170):
    """Same layout as the committed files: objects inline when they fit in `width` columns."""
    s = json.dumps(o, ensure_ascii=False)
    if len(s) + ind <= width or not isinstance(o, (dict, list)) or not o:
        return s
    pad = '  ' * (ind + 1)
    if isinstance(o, dict):
        items = [f'{pad}{json.dumps(k, ensure_ascii=False)}: {dump(v, ind + 1, width)}' for k, v in o.items()]
        return '{\n' + ',\n'.join(items) + '\n' + '  ' * ind + '}'
    return '[\n' + ',\n'.join(pad + dump(v, ind + 1, width) for v in o) + '\n' + '  ' * ind + ']'


def load(path):
    with open(path, encoding='utf-8') as f:
        return json.load(f)


def save(path, obj, width):
    with open(path, 'w', encoding='utf-8') as f:
        f.write(dump(obj, width=width) + '\n')


TERM_KEYS = ['term', 'aliases', 'short', 'long', 'symbol', 'unit', 'lessons', 'pages', 'see']
TARGET_KEYS = ['lesson', 'steps', 'note']


def norm_target(t):
    return {k: t[k] for k in TARGET_KEYS if k in t and t[k] not in (None, [], '')}


def merge_targets(old, new):
    """Add targets: same lesson -> union of steps (plan order kept), new lesson -> appended."""
    out = [dict(t) for t in old]
    for t in map(norm_target, new):
        same = next((o for o in out if o['lesson'] == t['lesson']), None)
        if same is None:
            out.append(t)
            continue
        steps = list(same.get('steps', []))
        for s in t.get('steps', []):
            if s not in steps:
                steps.append(s)
        if steps:
            same['steps'] = steps
        if t.get('note') and t['note'] not in same.get('note', ''):
            same['note'] = (same.get('note', '') + '; ' + t['note']).strip('; ')
    return out


def apply(req, unit, shared, log):
    man, glo, cov, fig = shared['tutorial'], shared['glossary'], shared['coverage'], shared['figures']
    if req.get('schema') != 1 or req.get('unit') != unit:
        raise SystemExit(f'{unit}/core_requests.json: schema must be 1 and unit "{unit}"')
    terms = glo['terms']
    by_name = {t['term'].lower(): t for t in terms}
    for t in req.get('glossary_add', []):
        t = {k: t[k] for k in TERM_KEYS if k in t}
        old = by_name.get(t['term'].lower())
        if old is None:
            terms.append(t)
            by_name[t['term'].lower()] = t
            log(f'glossary: add "{t["term"]}"')
        elif old != t:
            old.clear()
            old.update(t)
            log(f'glossary: replace "{t["term"]}"')
    for gl in req.get('glossary_link', []):
        t = by_name.get(gl['term'].lower())
        if t is None:
            raise SystemExit(f'{unit}: glossary_link "{gl["term"]}" is not a term')
        for key in ('lessons', 'pages'):
            vals = sorted(set(t.get(key, [])) | set(gl.get(key, [])))
            if vals != t.get(key, []):
                t[key] = vals
                log(f'glossary: "{t["term"]}" {key} -> {vals}')
    terms.sort(key=lambda t: t['term'].lower())
    for c in req.get('coverage', []):
        row_sel = c['row']
        if len(row_sel) != 1:
            raise SystemExit(f'{unit}: coverage row selector needs exactly one key: {row_sel}')
        (kind, key), = row_sel.items()
        table, field = {'section': ('sections', 'key'), 'figure': ('figures', 'figure'), 'table': ('tables', 'table'),
                        'equations': ('equations', None)}[kind]
        rows = cov[table]
        row = next((r for r in rows if (r['equations'][0] == key if field is None else r[field] == key)), None)
        if row is None:
            raise SystemExit(f'{unit}: coverage row {row_sel} does not exist')
        new = merge_targets(row['targets'], c['targets']) if c['op'] == 'add' else [norm_target(t) for t in c['targets']]
        if new != row['targets']:
            row['targets'] = new
            log(f'coverage: {kind} {key} targets -> {new}')
        if kind == 'figure':
            f = next(x for x in fig['figures'] if x['figure'] == key)
            if f.get('targets') != new:
                f['targets'] = new
    for fr in req.get('figures', []):
        f = next((x for x in fig['figures'] if x['figure'] == fr['figure']), None)
        if f is None:
            raise SystemExit(f'{unit}: figure {fr["figure"]} unknown')
        for k in ('caption_summary', 'csv', 'csv_planned', 'example', 'mode_note'):
            if k in fr and f.get(k) != fr[k]:
                f[k] = fr[k]
                log(f'figures: {fr["figure"]} {k} -> {fr[k]}')
        if f.get('csv_planned') is False or (f.get('csv') and f.get('csv_planned')):
            del f['csv_planned']
    unit_entry = next((u for u in man['units'] if u['dir'] == unit), None)
    for mr in req.get('manifest', []):
        l = next((x for x in unit_entry['lessons'] if x['id'] == mr['id']), None) if unit_entry else None
        if l is None:
            raise SystemExit(f'{unit}: manifest lesson {mr["id"]} is not in this unit')
        for k in ('title', 'tier', 'needs', 'tier_note'):
            if k in mr and l.get(k) != mr[k]:
                l[k] = mr[k]
                log(f'manifest: {mr["id"]} {k} -> {mr[k]}')


def main():
    ap = argparse.ArgumentParser(description=__doc__.split('\n')[0])
    ap.add_argument('--root', default=REPO)
    ap.add_argument('--into', default=REPO)
    ap.add_argument('--check', action='store_true')
    ap.add_argument('units', nargs='*')
    a = ap.parse_args()
    tdir = os.path.join(a.into, 'tutorial')
    files = {'tutorial': 170, 'glossary': 400, 'coverage': 170, 'figures': 170}
    shared = {k: load(os.path.join(tdir, f'{k}.json')) for k in files}
    before = json.dumps(shared, sort_keys=True)
    changes = []
    src = os.path.join(a.root, 'tutorial')
    units = sorted(d for d in os.listdir(src) if d.startswith('u') and os.path.isdir(os.path.join(src, d)))
    for unit in units:
        if a.units and unit not in a.units:
            continue
        path = os.path.join(src, unit, 'core_requests.json')
        if not os.path.isfile(path):
            continue
        apply(load(path), unit, shared, lambda m, u=unit: changes.append(f'[{u}] {m}'))
    for c in changes:
        print(c)
    changed = json.dumps(shared, sort_keys=True) != before
    if a.check:
        print('would change the shared files' if changed else 'nothing to merge')
        return 1 if changed else 0
    if changed:
        for k, w in files.items():
            save(os.path.join(tdir, f'{k}.json'), shared[k], w)
        print(f'merged {len(changes)} change(s); now run the bionet-tutorial-check suite')
    else:
        print('nothing to merge')
    return 0


if __name__ == '__main__':
    sys.exit(main())
