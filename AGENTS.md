# Tempo Studio

Use the installed graphify skill for architecture and dependency questions. Start with graphify-out/GRAPH_REPORT.md and graphify-out/graph.json. Refresh the local source index after structural changes with `python -m graphify update .` from this directory. Verify the affected source before editing.

Use the installed ponytail skill in full mode for implementation unless the user chooses another mode. Prefer the smallest complete change, reuse existing code and check affected behavior. Run `npm.cmd test` from studio for application changes. Keep generated graphs, local models and recordings out of application code.
