# Graph Report - ptsbooster  (2026-12-24)

## Corpus Check
- 50 files · ~78,958 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 132 file(s) not represented in the graph (top: .pcm 114, .err 4, .log 3)
- WARNING: 132 of 216 files seen (61%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 596 nodes · 1182 edges · 35 communities (20 shown, 15 thin omitted)
- Extraction: 91% EXTRACTED · 9% INFERRED · 0% AMBIGUOUS · INFERRED: 106 edges (avg confidence: 0.83)
- Token cost: 0 input · 0 output

## Community Hubs (Navigation)
- tempo.py
- engine.js
- main.js
- package.json
- ref_fs
- ui.js
- st
- vision.js
- common.js
- guide.js
- stats.js
- rust-app/src/main.rs
- Tempo Studio
- AGENTS.md
- vision.rs
- native/src/capture.rs
- rust-app/src/capture.rs
- media.rs
- lane_action
- lib.rs
- tempo
- tempo-vision
- .overlay
- ui.rs
- services.rs

## God Nodes (most connected - your core abstractions)
1. `rows()` - 29 edges
2. `st()` - 28 edges
3. `App` - 21 edges
4. `App` - 18 edges
5. `n()` - 18 edges
6. `label()` - 16 edges
7. `Handle` - 14 edges
8. `Handle` - 14 edges
9. `update()` - 13 edges
10. `caption()` - 12 edges

## Surprising Connections (you probably didn't know these)
- `run()` --references--> `test`  [INFERRED]
  rust-app/src/vision.rs → studio/package.json
- `ask()` --calls--> `root()`  [INFERRED]
  rust-app/src/services.rs → rust-app/src/main.rs
- `cache_icons()` --calls--> `root()`  [INFERRED]
  rust-app/src/services.rs → rust-app/src/main.rs
- `start()` --references--> `Event`  [INFERRED]
  rust-app/src/voice.rs → rust-app/src/main.rs
- `App` --references--> `Db`  [INFERRED]
  rust-app/src/main.rs → rust-app/src/game.rs

## Import Cycles
- None detected.

## Communities (35 total, 15 thin omitted)

### Community 0 - "tempo.py"
Cohesion: 0.06
Nodes (22): bannerimage(), BannerText, change(), clock(), drawmap(), icons(), lookup(), merge() (+14 more)

### Community 1 - "engine.js"
Cohesion: 0.06
Nodes (37): adapt(), heroes, profiles, rules, Analyst, distance(), mainIssue(), RoleTracker (+29 more)

### Community 2 - "main.js"
Cohesion: 0.07
Nodes (45): ask(), context(), exe, {execFile}, facts(), model, path, Match (+37 more)

### Community 3 - "package.json"
Cohesion: 0.08
Nodes (26): cheerio, electron, koffi, sharp, sherpa-onnx-node, sherpa-onnx-win-x64, client, front (+18 more)

### Community 4 - "ref_fs"
Cohesion: 0.06
Nodes (36): fs, get(), main(), run, fs, out, queue, run (+28 more)

### Community 5 - "ui.js"
Cohesion: 0.23
Nodes (18): build(), button(), draft(), draw(), drawScout(), events(), groups, metrics() (+10 more)

### Community 6 - "st"
Cohesion: 0.10
Nodes (23): ability_key(), button_offset(), clock(), Db, dist(), Game, n(), ROLES (+15 more)

### Community 7 - "vision.js"
Cohesion: 0.20
Nodes (7): estimate(), heroes, opponent(), path, {spawn}, ultimate, Vision

### Community 8 - "common.js"
Cohesion: 0.31
Nodes (7): escapeHTML(), html(), item(), marker(), radar(), ready, txt()

### Community 9 - "guide.js"
Cohesion: 0.32
Nodes (5): guidance(), guideClick(), renderIssues(), selected, showGuide()

### Community 10 - "stats.js"
Cohesion: 0.50
Nodes (6): average(), calcScore(), gameGrade(), radarChart(), sampleStats(), statistics()

### Community 11 - "rust-app/src/main.rs"
Cohesion: 0.06
Nodes (23): App, coaching_hud(), combat_signals(), data(), Event, Caption, Chat, Hot (+15 more)

### Community 12 - "Tempo Studio"
Cohesion: 0.40
Nodes (4): Tempo Studio, Данные и ограничения, Разработка, Управление

### Community 14 - "vision.rs"
Cohesion: 0.11
Nodes (18): Bar, blue(), plus_buttons(), red(), run(), scan(), start(), Track (+10 more)

### Community 15 - "native/src/capture.rs"
Cohesion: 0.23
Nodes (15): BitBlt(), CreateCompatibleDC(), CreateDIBSection(), DeleteDC(), DeleteObject(), GdiFlush(), GetClientRect(), GetDC() (+7 more)

### Community 16 - "rust-app/src/capture.rs"
Cohesion: 0.20
Nodes (18): BitBlt(), CreateCompatibleDC(), CreateDIBSection(), DeleteDC(), DeleteObject(), GdiFlush(), GetClientRect(), GetDC() (+10 more)

### Community 17 - "media.rs"
Cohesion: 0.11
Nodes (7): cover(), lrc_timing(), lyrics(), mixer(), Player, read_lines(), Track

### Community 22 - ".overlay"
Cohesion: 0.21
Nodes (8): App, bold(), INK, RIM, SAND, surface(), wave(), words()

### Community 30 - "ui.rs"
Cohesion: 0.13
Nodes (15): BG, BLOCKS, DIM, EDGE, FG, GOLD, GREEN, HOT (+7 more)

### Community 31 - "services.rs"
Cohesion: 0.21
Nodes (7): ask(), cache_icons(), cmd(), listen(), meta(), stratz(), token()

## Knowledge Gaps
- **8 isolated node(s):** `Caption`, `Chat`, `Stratz`, `Glass`, `Lane` (+3 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 206 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **15 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `scripts` connect `vision.rs` to `package.json`?**
  _High betweenness centrality (0.369) - this node is a cross-community bridge._
- **Are the 18 inferred relationships involving `rows()` (e.g. with `.overlay()` and `.update_data()`) actually correct?**
  _`rows()` has 18 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Caption`, `Chat`, `Stratz` to the rest of the system?**
  _8 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `tempo.py` be split into smaller, more focused modules?**
  _Cohesion score 0.058673469387755105 - nodes in this community are weakly interconnected._
- **Why does `electron` connect `package.json` to `main.js`?**
  _High betweenness centrality (0.318) - this node is a cross-community bridge._
- **Are the 18 inferred relationships involving `st()` (e.g. with `.overlay()` and `.record()`) actually correct?**
  _`st()` has 18 INFERRED edges - model-reasoned connections that need verification._
- **Should `engine.js` be split into smaller, more focused modules?**
  _Cohesion score 0.06019871420222092 - nodes in this community are weakly interconnected._