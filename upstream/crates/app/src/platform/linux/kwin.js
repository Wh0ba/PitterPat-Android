const NAME = "io.github.rephlexzero.Pitterpat";

function tell() {
  const p = workspace.cursorPos;
  callDBus(NAME, "/Pointer", NAME, "Moved", `${p.x},${p.y}`);
}
workspace.cursorPosChanged.connect(tell);
tell();

function look() {
  const here = workspace.currentDesktop.id;
  const front = new Map();
  for (const w of workspace.stackingOrder) {
    const seen = w.onAllDesktops || w.desktops.some((d) => d.id === here);
    if (w.normalWindow && !w.minimized && seen)
      front.set(w.output.name, w);
  }
  const middles = [...front.values()].filter((w) => w.fullScreen).map((w) => {
    const g = w.frameGeometry;
    return `${g.x + g.width / 2},${g.y + g.height / 2}`;
  });
  callDBus(NAME, "/Pointer", NAME, "Covered", middles.join(";"));
}

function watch(w) {
  w.fullScreenChanged.connect(look);
  w.minimizedChanged.connect(look);
  w.outputChanged.connect(look);
}

if (workspace.stackingOrder) {
  workspace.stackingOrder.forEach(watch);
  workspace.windowAdded.connect(watch);
  workspace.windowAdded.connect(look);
  workspace.windowRemoved.connect(look);
  workspace.windowActivated.connect(look);
  workspace.currentDesktopChanged.connect(look);
  look();
}
