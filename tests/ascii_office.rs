//! Frames printed by `--snapshot` for a synthetic office.

mod common;

use std::path::Path;

use common::{office, run};

fn snapshot(root: &Path, size: &str) -> String {
    let output = run(root, &["--snapshot", size]);
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn snapshot_fits_the_office_and_table_to_the_terminal() {
    let root = office();

    assert_eq!(snapshot(&root, "80x24"), FRAME_80X24);
    assert_eq!(snapshot(&root, "120x22"), FRAME_120X22);
    assert_eq!(snapshot(&root, "160x40"), FRAME_160X40);
    assert_eq!(snapshot(&root, "36x8"), FRAME_36X8);
}

/// Rooms with more agents than fit as sprites list each agent's face and name.
const FRAME_80X24: &str = "\
┌ Agent Office ──────────────── 3 need attention · 5 working · 1 idle · 1 home ┐
│┌ Research · 1 working ──┐┌ Design · 0 working ────┐┌ Dev · 2 working ───────┐│
││ ▄▀▀▄                   ││                        ││ █oo█ Health endpoint   ││
││ █o █ ┌┬┐               ││                        ││ █oo█ web · main        ││
││ ▐██▌▄│││               ││                        ││                        ││
││ Map the sidebar layout ││                        ││                        ││
│┌ Test · 1 working ──────┐┌ Review · 1 working ────┐┌ Idle · 4 ──────────────┐│
││ ▄▀▀▄                   ││ ▄▀▀▄                   ││ █--█ lint · main       ││
││ █--█                   ││ █o █ ▐=▌               ││ █--█ infra · ops-7     ││
││ ▐██▌ z                 ││ ▐██▌▄▐=▌               ││ █--█ notes · main      ││
││ billing · main         ││ Sidebar docs           ││ █^^█ scratch · main    ││
│└────────────────────────┘└────────────────────────┘└────────────────────────┘│
│  Agent             Room ▼    Ticket   PR      Last action       Age  Status  │
│! lint · main       Idle               GH #12  GH #12 ready…     3m   PR ready│
│! infra · ops-7     Idle      OPS-7            Which cache…      4m   question│
│! notes · main      Idle                       Done.             10m  reply   │
│  Map the sidebar…  Research                   Glob **/nav*.md   2s   active  │
│  Health endpoint   Dev       ABC-123          Edit main.rs      1h   active  │
│  web · main        Dev                        Bash npm run      8s   active  │
│  billing · main    Test                       Bash npm test     1m   idle 6s │
│  Sidebar docs      Review             GH #7   Bash gh pr        1h   active  │
│  scratch · main    Idle                                         7m   idle 7m │
│  old · main                                                     2h   home 2h │
└ q quit ──────────────────────────────────────────────────────────────────────┘
";

/// Wide enough for every column and key hint, so Last action takes the spare
/// width, and for two sprites side by side in Dev.
const FRAME_120X22: &str = "\
┌ Agent Office ──────────────────────────────────────────────────────── 3 need attention · 5 working · 1 idle · 1 home ┐
│┌ Research · 1 working ───────────────┐┌ Design · 0 working ──────────────────┐┌ Dev · 2 working ────────────────────┐│
││ ▄▀▀▄                                ││                                      ││ ▄▀▀▄ ┌──┐         ▄▀▀▄ ┌──┐         ││
││ █o █ ┌┬┐                            ││                                      ││ █oo█ │▄ │         █oo█ │▄▄│         ││
││ ▐██▌▄│││                            ││                                      ││ ▐██▙▄└──┘         ▐██▛▀└──┘         ││
││ Map the sidebar layout              ││                                      ││ Health endpoint   web · main        ││
│┌ Test · 1 working ───────────────────┐┌ Review · 1 working ──────────────────┐┌ Idle · 4 ───────────────────────────┐│
││ ▄▀▀▄                                ││ ▄▀▀▄                                 ││ █--█ lint · main                    ││
││ █--█                                ││ █o █ ▐=▌                             ││ █--█ infra · ops-7                  ││
││ ▐██▌ z                              ││ ▐██▌▄▐=▌                             ││ █--█ notes · main                   ││
││ billing · main                      ││ Sidebar docs                         ││ █^^█ scratch · main                 ││
│└─────────────────────────────────────┘└──────────────────────────────────────┘└─────────────────────────────────────┘│
│  Agent                   Room ▼    Ticket   PR      Model     Context  Output  Last action              Age  Status  │
│! lint · main             Idle               GH #12  opus-5.5  41k      900     GH #12 ready for review  3m   PR ready│
│! infra · ops-7           Idle      OPS-7            opus-5.5                   Which cache store?       4m   question│
│! notes · main            Idle                       opus-5.5  41k      900     Done.                    10m  reply   │
│  Map the sidebar layout  Research                   opus-5.5                   Glob **/nav*.md          2s   active  │
│  Health endpoint         Dev       ABC-123          opus-5.5                   Edit main.rs             1h   active  │
│  web · main              Dev                        opus-5.5                   Bash npm run             8s   active  │
│  billing · main          Test                       opus-5.5  41k      900     Bash npm test            1m   idle 6s │
│  Sidebar docs            Review             GH #7   opus-5.5                   Bash gh pr               1h   active  │
└ q quit · ↑↓←→ select · enter open · s sort: room · r rescan ─────────────────────────────────────────────────────────┘
";

/// Tall enough for two rows of sprites, so the Idle room wraps its four.
const FRAME_160X40: &str = "\
┌ Agent Office ──────────────────────────────────────────────────────────────────────────────────────────────── 3 need attention · 5 working · 1 idle · 1 home ┐
│┌ Research · 1 working ─────────────────────────────┐┌ Design · 0 working ──────────────────────────────┐┌ Dev · 2 working ──────────────────────────────────┐│
││ ▄▀▀▄                                              ││                                                  ││ ▄▀▀▄ ┌──┐               ▄▀▀▄ ┌──┐                 ││
││ █o █ ┌┬┐                                          ││                                                  ││ █oo█ │▄ │               █oo█ │▄▄│                 ││
││ ▐██▌▄│││                                          ││                                                  ││ ▐██▙▄└──┘               ▐██▛▀└──┘                 ││
││ Map the sidebar layout                            ││                                                  ││ Health endpoint         web · main                ││
││                                                   ││                                                  ││                                                   ││
││                                                   ││                                                  ││                                                   ││
││                                                   ││                                                  ││                                                   ││
││                                                   ││                                                  ││                                                   ││
│┌ Test · 1 working ─────────────────────────────────┐┌ Review · 1 working ──────────────────────────────┐┌ Idle · 4 ─────────────────────────────────────────┐│
││ ▄▀▀▄                                              ││ ▄▀▀▄                                             ││ ▄▀▀▄  ~                 ▄▀▀▄   ~                  ││
││ █--█                                              ││ █o █ ▐=▌                                         ││ █--█   ~                █--█  ~                   ││
││ ▐██▌ z                                            ││ ▐██▌▄▐=▌                                         ││ ▐██▌ ▀█▀                ▐██▌ ▀█▀                  ││
││ billing · main                                    ││ Sidebar docs                                     ││ lint · main             infra · ops-7             ││
││                                                   ││                                                  ││ ▄▀▀▄                    ▄▀▀▄  ~                   ││
││                                                   ││                                                  ││ █--█▀█▀                 █^^█  ~                   ││
││                                                   ││                                                  ││ ▐██▙                    ▐██▌ ▀█▀                  ││
││                                                   ││                                                  ││ notes · main            scratch · main            ││
│└───────────────────────────────────────────────────┘└──────────────────────────────────────────────────┘└───────────────────────────────────────────────────┘│
│  Agent                   Room ▼    Ticket   PR      Model     Context  Output  Last action                                                      Age  Status  │
│! lint · main             Idle               GH #12  opus-5.5  41k      900     GH #12 ready for review                                          3m   PR ready│
│! infra · ops-7           Idle      OPS-7            opus-5.5                   Which cache store?                                               4m   question│
│! notes · main            Idle                       opus-5.5  41k      900     Done.                                                            10m  reply   │
│  Map the sidebar layout  Research                   opus-5.5                   Glob **/nav*.md                                                  2s   active  │
│  Health endpoint         Dev       ABC-123          opus-5.5                   Edit main.rs                                                     1h   active  │
│  web · main              Dev                        opus-5.5                   Bash npm run                                                     8s   active  │
│  billing · main          Test                       opus-5.5  41k      900     Bash npm test                                                    1m   idle 6s │
│  Sidebar docs            Review             GH #7   opus-5.5                   Bash gh pr                                                       1h   active  │
│  scratch · main          Idle                       opus-5.5  41k      900                                                                      7m   idle 7m │
│  old · main                                         opus-5.5  41k      900                                                                      2h   home 2h │
│                                                                                                                                                              │
│                                                                                                                                                              │
│                                                                                                                                                              │
│                                                                                                                                                              │
│                                                                                                                                                              │
│                                                                                                                                                              │
│                                                                                                                                                              │
│                                                                                                                                                              │
└ q quit · ↑↓←→ select · enter open · s sort: room · r rescan · drag edge resize ──────────────────────────────────────────────────────────────────────────────┘
";

/// Too small for the office, and too narrow for both titles, so the counts win.
const FRAME_36X8: &str = "\
┌ 3 need attention · 5 working · 1…┐
│Terminal too small for the office │
│  Agent            Last action    │
│! lint · main      GH #12 ready…  │
│! infra · ops-7    Which cache…   │
│! notes · main     Done.          │
│  Map the…         Glob **/nav*.md│
└ q quit ──────────────────────────┘
";
