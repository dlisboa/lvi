#!/usr/bin/env python3
"""Generate the SVG diagrams for docs/rope.md.

Run: python3 docs/diagrams/generate.py docs/diagrams
The SVG files are committed. Edit this file and run it again to change them.
The shared <style> makes the diagrams readable on light and dark pages.
"""
import sys, os, html
OUT = sys.argv[1]

STYLE = """<style>
  .bg{fill:#fbfbfd;stroke:#d8dbe3}
  .t{font:13px ui-monospace,'SF Mono',Menlo,monospace;fill:#1f2430}
  .s{font:11px ui-monospace,'SF Mono',Menlo,monospace;fill:#6b7280}
  .h{font:bold 14px ui-monospace,'SF Mono',Menlo,monospace;fill:#1f2430}
  .nl{fill:#9aa3b5}
  .node{fill:#eef2ff;stroke:#5468c4;stroke-width:1.2}
  .leaf{fill:#ecf7ef;stroke:#3f8f5a;stroke-width:1.2}
  .fold{fill:#f1f2f5;stroke:#b4bac6;stroke-dasharray:4 3}
  .hl{fill:#fff1e2;stroke:#e07b24;stroke-width:2.4}
  .edge{stroke:#9aa3b5;stroke-width:1.4;fill:none}
  .edgehl{stroke:#e07b24;stroke-width:2.6;fill:none}
  .del{fill:#fde8e8;stroke:#c0392b}
  .ins{fill:#e3f5e8;stroke:#2e8b57}
  .ret{fill:#eef2ff;stroke:#5468c4}
  .delt,.inst,.rett,.hlt{font:13px ui-monospace,'SF Mono',Menlo,monospace}
  .delt{fill:#c0392b} .inst{fill:#2e8b57} .rett{fill:#5468c4} .hlt{fill:#c2620f}
  .strike{stroke:#c0392b;stroke-width:2}
  .cur{fill:#e07b24}
  .arrow{stroke:#e07b24;stroke-width:1.6;fill:none;stroke-dasharray:5 3}
  .map{stroke:#9aa3b5;stroke-width:1.2;fill:none}
  @media (prefers-color-scheme: dark){
    .bg{fill:#1b1d26;stroke:#2c3040}
    .t,.h{fill:#e6e8ef} .s{fill:#9aa0ae} .nl{fill:#5f677b}
    .node{fill:#232a45;stroke:#7f95f0} .leaf{fill:#1d3326;stroke:#6cc28a}
    .fold{fill:#23262f;stroke:#4a5060}
    .hl{fill:#3a2a18;stroke:#ffa657} .edge{stroke:#5a6278} .edgehl{stroke:#ffa657}
    .del{fill:#3b1f22;stroke:#f07178} .ins{fill:#1d3326;stroke:#6cc28a} .ret{fill:#232a45;stroke:#7f95f0}
    .delt{fill:#f07178} .inst{fill:#6cc28a} .rett{fill:#8fa4f5} .hlt{fill:#ffa657}
    .strike{stroke:#f07178} .cur{fill:#ffa657} .arrow{stroke:#ffa657} .map{stroke:#5a6278}
  }
</style>"""

def doc(w, h, body):
    return (f'<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}">\n'
            f'{STYLE}\n<rect class="bg" x="0.5" y="0.5" width="{w-1}" height="{h-1}" rx="10"/>\n{body}</svg>\n')

def text(x, y, s, cls="t", anchor="start"):
    return f'<text class="{cls}" x="{x}" y="{y}" text-anchor="{anchor}" xml:space="preserve">{s}</text>\n'

def chunk(s):
    """Show a text chunk; draw each newline as a dim ↵."""
    parts = []
    for i, piece in enumerate(s.split("\n")):
        if i: parts.append('<tspan class="nl">↵</tspan>')
        parts.append(html.escape(piece))
    return "".join(parts)

def box(x, y, w, h, cls, rx=6):
    return f'<rect class="{cls}" x="{x}" y="{y}" width="{w}" height="{h}" rx="{rx}"/>\n'

def edge(x1, y1, x2, y2, hl=False):
    c = "edgehl" if hl else "edge"
    my = (y1 + y2) / 2
    return f'<path class="{c}" d="M{x1},{y1} C{x1},{my} {x2},{my} {x2},{y2}"/>\n'

SW, SH = 116, 42   # slot size in an internal node
LW, LH = 112, 40   # leaf size

def internal(x, y, slots, hl_slot=None, hl_node=False, label=""):
    """An internal node: a row of slots. Each slot is (chars, breaks)."""
    out = box(x - 4, y - 4, SW * len(slots) + 8, SH + 8, "hl" if hl_node else "node", 8)
    for i, (c, b) in enumerate(slots):
        sx = x + i * SW
        cls = "hl" if i == hl_slot else "node"
        out += box(sx + 2, y + 2, SW - 4, SH - 4, cls, 4)
        out += text(sx + SW / 2, y + 18, f"chars {c}", "t", "middle")
        out += text(sx + SW / 2, y + 33, f"breaks {b}", "s", "middle")
    if label:
        out += text(x - 12, y + 26, label, "s", "end")
    return out

def leaf(cx, y, s, rng, hl=False):
    x = cx - LW / 2
    out = box(x, y, LW, LH, "hl" if hl else "leaf")
    out += text(cx, y + 25, chunk(s), "t", "middle")
    out += text(cx, y + LH + 15, rng, "s", "middle")
    return out

def slot_bottom(x, i, y):
    return x + i * SW + SW / 2, y + SH + 4

LEAVES = [("one\ntw", "chars 0–5"), ("o\nthr", "6–10"), ("ee\nfo", "11–15"), ("ur\n", "16–18")]

def tree(hl=None):
    """The example tree. hl: set of ids to highlight: rootB, B, B0, leaf2."""
    hl = hl or set()
    rx, ry = 262, 66
    ax, bx, iy = 82, 442, 156
    ly = 252
    out = internal(rx, ry, [(11, 2), (8, 2)], hl_slot=1 if "rootB" in hl else None, label="root")
    out += internal(ax, iy, [(6, 1), (5, 1)], label="A")
    out += internal(bx, iy, [(5, 1), (3, 1)], hl_slot=0 if "B0" in hl else None, label="B")
    for i, nx in enumerate([ax, bx]):
        x1, y1 = slot_bottom(rx, i, ry)
        out += edge(x1, y1, nx + SW, iy - 4, hl=(i == 1 and "rootB" in hl))
    centers = [ax + SW / 2, ax + SW * 1.5, bx + SW / 2, bx + SW * 1.5]
    for i, (s, rng) in enumerate(LEAVES):
        parent = ax if i < 2 else bx
        x1, y1 = slot_bottom(parent, i % 2, iy)
        out += edge(x1, y1, centers[i], ly, hl=(i == 2 and "B0" in hl))
        out += leaf(centers[i], ly, s, rng, hl=(i == 2 and "leaf2" in hl))
    return out

def rope_tree():
    body = text(24, 32, 'Rope for "one↵two↵three↵four↵": 19 chars, 4 line breaks', "h")
    body += text(24, 50, "Leaves are tiny here so the tree fits. A real leaf holds up to ~990 bytes.", "s")
    body += tree()
    body += text(24, 330, "Each slot stores the totals of the subtree below it. A slot also stores the byte", "s")
    body += text(24, 346, "count and the UTF-16 surrogate count (not shown). All leaves are at the same depth.", "s")
    return doc(760, 366, body)

def rope_lookup():
    body = text(24, 32, "char_to_line(15): walk down, add the counts of the skipped slots", "h")
    body += text(24, 50, 'Char 15 is the "o" of "four" (line 3).', "s")
    body += tree({"rootB", "B0", "leaf2"})
    steps = [
        "1. root: 15 ≥ 11, so skip slot 0. Skipped: 11 chars, 2 breaks. Take slot 1 (B).",
        "2. B: 15 − 11 = 4. 4 &lt; 5, so take slot 0. Nothing more is skipped.",
        '3. leaf "ee↵fo": count the breaks before offset 4. There is 1.',
        "4. line = 2 (skipped) + 1 (in the leaf) = 3.   Cost: one slot scan per level, O(log n).",
    ]
    for i, s in enumerate(steps):
        body += text(24, 334 + i * 18, s, "t")
    return doc(760, 416, body)

def mini_tree(y0, b_slots, b_leaves, root_b, hl):
    """Root, a folded A, B and B's leaves. hl: ids to highlight."""
    rx, bx, iy, ly = 262, 380, y0 + 92, y0 + 186
    out = internal(rx, y0, [(11, 2), root_b], hl_slot=1 if "root" in hl else None, label="root")
    out += box(84, iy - 4, 200, SH + 8, "fold", 8)
    out += text(184, iy + 26, "A (unchanged)", "s", "middle")
    x1, y1 = slot_bottom(rx, 0, y0)
    out += edge(x1, y1, 184, iy - 4)
    out += internal(bx, iy, b_slots, hl_node="B" in hl, label="B")
    x1, y1 = slot_bottom(rx, 1, y0)
    out += edge(x1, y1, bx + SW * len(b_slots) / 2, iy - 4, hl="root" in hl)
    for i, (s, rng) in enumerate(b_leaves):
        cx = bx + SW * i + SW / 2
        x1, y1 = slot_bottom(bx, i, iy)
        lit = i in hl
        out += edge(x1, y1, cx, ly, hl=lit)
        out += leaf(cx, ly, s, rng, hl=lit)
    return out

def rope_insert():
    body = text(24, 32, 'insert(14, "1234"): edit one leaf, split it if it is full, fix the counts upward', "h")
    body += text(24, 58, "Before", "h")
    body += mini_tree(74, [(5, 1), (3, 1)], [("ee\nfo", "11–15"), ("ur\n", "16–18")], (8, 2), set())
    body += text(24, 366, "After (leaf limit in this picture: 6 chars)", "h")
    body += mini_tree(382, [(5, 1), (4, 0), (3, 1)],
                      [("ee\n12", "11–15"), ("34fo", "16–19"), ("ur\n", "20–22")], (12, 2), {"root", "B", 0, 1})
    notes = [
        '1. Walk down to the leaf that holds char 14 (as in a lookup): "ee↵fo", offset 3.',
        '2. Insert into the leaf: "ee↵1234fo" has 9 chars. That is over the limit,',
        "   so split it into two leaves. B gets one more slot.",
        "3. Walk back up and fix the counts on the path: B's slots, then root slot 1 (8 → 12).",
        "   Only the nodes on one path change: O(log n). Nodes are in Arcs: a clone of the old",
        "   rope (for example, for a snapshot) shares subtree A and costs O(1).",
    ]
    for i, s in enumerate(notes):
        body += text(24, 676 + i * 18, s, "t")
    return doc(760, 790, body)

CW = 40

def cells(x0, y, chars, classes, idx=True):
    out = ""
    for i, (c, cls) in enumerate(zip(chars, classes)):
        x = x0 + i * CW
        out += box(x + 2, y, CW - 4, 34, cls, 4)
        tcls = {"del": "delt", "ins": "inst"}.get(cls, "t")
        out += text(x + CW / 2, y + 23, html.escape(c), tcls, "middle")
        if idx:
            out += text(x + CW / 2, y - 6, str(i), "s", "middle")
    return out

def bracket(x1, x2, y, label, cls, up=True):
    d = -6 if up else 6
    out = f'<path class="map" d="M{x1+3},{y+d} L{x1+3},{y} L{x2-3},{y} L{x2-3},{y+d}"/>\n'
    return out + text((x1 + x2) / 2, y + (-10 if up else 18), label, cls, "middle")

def changeset():
    global CW
    old_cw, CW = CW, 60
    x0 = 150
    body = text(24, 32, 'ChangeSet on "abcdef":  Retain 2 · Delete 1 · Insert "XY" · Retain 3', "h")
    body += text(24, 100, "before", "s")
    body += cells(x0, 78, "abcdef", ["ret", "ret", "del", "ret", "ret", "ret"])
    body += f'<line class="strike" x1="{x0+2*CW+6}" y1="{95}" x2="{x0+3*CW-6}" y2="{95}"/>\n'
    body += bracket(x0, x0 + 2 * CW, 132, "Retain 2", "rett", up=False)
    body += bracket(x0 + 2 * CW, x0 + 3 * CW, 132, "Delete 1", "delt", up=False)
    body += bracket(x0 + 3 * CW, x0 + 6 * CW, 132, "Retain 3", "rett", up=False)
    ny = 220
    for o, n in [(0, 0), (1, 1), (3, 4), (4, 5), (5, 6)]:
        body += edge(x0 + o * CW + CW / 2, 160, x0 + n * CW + CW / 2, ny - 18)
    body += bracket(x0 + 2 * CW, x0 + 4 * CW, ny - 22, 'Insert "XY"', "inst", up=True)
    body += text(24, ny + 22, "after", "s")
    body += cells(x0, ny, "abXYdef", ["ret", "ret", "ins", "ins", "ret", "ret", "ret"])
    notes = [
        "apply walks the ops with one index: Retain moves it, Delete removes, Insert adds.",
        'invert (with the old text) gives:  Retain 2 · Delete 2 · Insert "c" · Retain 3',
        "len_before = 6, len_after = 7.",
    ]
    for i, s in enumerate(notes):
        body += text(24, 290 + i * 18, s, "t")
    CW = old_cw
    return doc(720, 350, body)

def changeset_map():
    x0 = 40
    global CW
    old_cw, CW = CW, 30
    old = "foo bar foo baz"
    new = "quux bar quux baz"
    ocls = ["del"] * 3 + ["ret"] * 5 + ["del"] * 3 + ["ret"] * 4
    ncls = ["ins"] * 4 + ["ret"] * 5 + ["ins"] * 4 + ["ret"] * 4
    body = text(24, 32, "One changeset for two cursors' edits, and map_pos for three cursors", "h")
    body += text(24, 50, 'Edits: replace 0..3 and 8..11 with "quux". Ops: Delete 3 · Insert "quux" · Retain 5 ·', "s")
    body += text(24, 66, '       Delete 3 · Insert "quux" · Retain 4', "s")
    body += text(x0 - 4, 104, "old", "s", "end")
    body += cells(x0, 100, old.replace(" ", "␣"), ocls)
    ny = 250
    body += cells(x0, ny, new.replace(" ", "␣"), ncls)
    body += text(x0 - 4, ny + 4, "new", "s", "end")
    curs = [("c1", 0, 4, "After"), ("c2", 4, 5, "Before"), ("c3", 12, 14, "Before")]
    for name, o, n, assoc in curs:
        ox, nx = x0 + o * CW + CW / 2, x0 + n * CW + CW / 2
        body += f'<path class="cur" d="M{ox-6},{148} L{ox+6},{148} L{ox},{140} Z"/>\n'
        body += text(ox, 164, name, "hlt", "middle")
        body += f'<path class="arrow" d="M{ox},{170} C{ox},{205} {nx},{205} {nx},{ny-18}"/>\n'
        body += f'<path class="cur" d="M{nx-6},{ny-20} L{nx+6},{ny-20} L{nx},{ny-12} Z"/>\n'
    notes = [
        "c1  0 → 4   0 is in a deleted range, so it moves to the end of that range (3).",
        "            At the insert, Assoc::After puts it after \"quux\": 4.",
        "c2  4 → 5   in a retained range: shift by the size change before it (+1).",
        "c3 12 → 14  in a retained range: shift by +1 and +1.",
    ]
    for i, s in enumerate(notes):
        body += text(24, 318 + i * 18, s, "t")
    CW = old_cw
    return doc(780, 400, body)

def edit_x():
    """`x` on the "c" of "abcd": the changeset, the inverse and the history step."""
    global CW
    old_cw, CW = CW, 72
    x0 = 140
    body = text(24, 32, 'x on "abcd" with the cursor on c: one ChangeSet, one history step', "h")
    body += text(24, 100, "rope before", "s")
    body += cells(x0, 78, "abcd", ["ret", "ret", "del", "ret"])
    body += f'<line class="strike" x1="{x0+2*CW+6}" y1="95" x2="{x0+3*CW-6}" y2="95"/>\n'
    body += f'<path class="cur" d="M{x0+2.5*CW-6},124 L{x0+2.5*CW+6},124 L{x0+2.5*CW},116 Z"/>\n'
    body += bracket(x0, x0 + 2 * CW, 140, "Retain 2", "rett", up=False)
    body += bracket(x0 + 2 * CW, x0 + 3 * CW, 140, "Delete 1", "delt", up=False)
    body += bracket(x0 + 3 * CW, x0 + 4 * CW, 140, "Retain 1", "rett", up=False)
    ny = 236
    for o, n in [(0, 0), (1, 1), (3, 2)]:
        body += edge(x0 + o * CW + CW / 2, 166, x0 + n * CW + CW / 2, ny - 22)
    body += text(24, ny + 22, "rope after", "s")
    body += cells(x0, ny, "abd", ["ret", "ret", "ret"])
    body += f'<path class="cur" d="M{x0+2.5*CW-6},{ny+46} L{x0+2.5*CW+6},{ny+46} L{x0+2.5*CW},{ny+38} Z"/>\n'
    body += box(470, 74, 250, 176, "node", 8)
    body += text(482, 96, "History: one Step", "h")
    lines = ["forward  Retain 2", "         Delete 1", "         Retain 1",
             'inverse  Retain 2', '         Insert "c"', "         Retain 1",
             "cursors  before: 2", "         after:  2"]
    for i, l in enumerate(lines):
        body += text(482, 118 + i * 16, l, "t")
    notes = [
        "1. delete_char runs the operator d with the motion l: range 2..3.",
        "2. Document::apply computes the inverse from the old rope, applies the",
        "   changeset, maps the cursors and records (forward, inverse) in a new step.",
        '3. u applies the inverse: Insert "c" at 2. The cursor goes back to 2.',
    ]
    for i, l in enumerate(notes):
        body += text(24, 320 + i * 18, l, "t")
    CW = old_cw
    return doc(740, 400, body)

for name, fn in [("rope-tree", rope_tree), ("edit-x", edit_x), ("rope-lookup", rope_lookup), ("rope-insert", rope_insert),
                 ("changeset", changeset), ("changeset-map", changeset_map)]:
    open(os.path.join(OUT, name + ".svg"), "w").write(fn())
    print(name)
