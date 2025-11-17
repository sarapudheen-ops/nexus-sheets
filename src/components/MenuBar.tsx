import { useState, useRef, useEffect } from "react";

interface MenuBarProps {
  onNewSheet: () => void;
  onOpen: () => void;
  onSave: () => void;
  onExport: () => void;
  onPrint: () => void;
  onUndo: () => void;
  onRedo: () => void;
  onFind: () => void;
  onReplace: () => void;
  onNameManager: () => void;
  onChartDialog: () => void;
  onSheetProtection: () => void;
  onFormatCells: () => void;
  onSort: () => void;
  onFilter: () => void;
}

type MenuKey = "File" | "Edit" | "View" | "Insert" | "Format" | "Data" | "Help";

export default function MenuBar(props: MenuBarProps) {
  const [openMenu, setOpenMenu] = useState<MenuKey | null>(null);
  const refs = {
    File: useRef<HTMLDivElement>(null),
    Edit: useRef<HTMLDivElement>(null),
    View: useRef<HTMLDivElement>(null),
    Insert: useRef<HTMLDivElement>(null),
    Format: useRef<HTMLDivElement>(null),
    Data: useRef<HTMLDivElement>(null),
    Help: useRef<HTMLDivElement>(null),
  };

  useEffect(() => {
    const onDocClick = (e: MouseEvent) => {
      if (!openMenu) return;
      const ref = refs[openMenu].current;
      if (ref && !ref.contains(e.target as Node)) setOpenMenu(null);
    };
    document.addEventListener("mousedown", onDocClick);
    return () => document.removeEventListener("mousedown", onDocClick);
  }, [openMenu]);

  const MenuButton = ({ name }: { name: MenuKey }) => (
    <div
      className={`menubar-item ${openMenu === name ? "active" : ""}`}
      onClick={() => setOpenMenu(openMenu === name ? null : name)}
      onMouseEnter={() => openMenu && setOpenMenu(name)}
      role="button"
      tabIndex={0}
    >
      {name}
    </div>
  );

  const Item = ({ label, shortcut, onClick, disabled }: { label: string; shortcut?: string; onClick: () => void; disabled?: boolean }) => (
    <button className="menuitem" onClick={() => { onClick(); setOpenMenu(null); }} disabled={disabled}>
      <span>{label}</span>
      {shortcut && <span className="shortcut">{shortcut}</span>}
    </button>
  );

  return (
    <div className="menubar">
      <div className="menubar-left">
        <div ref={refs.File} className="menubar-group">
          <MenuButton name="File" />
          {openMenu === "File" && (
            <div className="menu">
              <Item label="New Sheet" shortcut="Shift+N" onClick={props.onNewSheet} />
              <Item label="Open..." shortcut="Ctrl+O" onClick={props.onOpen} />
              <Item label="Save" shortcut="Ctrl+S" onClick={props.onSave} />
              <Item label="Export..." onClick={props.onExport} />
              <Item label="Print / PDF" shortcut="Ctrl+P" onClick={props.onPrint} />
            </div>
          )}
        </div>

        <div ref={refs.Edit} className="menubar-group">
          <MenuButton name="Edit" />
          {openMenu === "Edit" && (
            <div className="menu">
              <Item label="Undo" shortcut="Ctrl+Z" onClick={props.onUndo} />
              <Item label="Redo" shortcut="Ctrl+Y" onClick={props.onRedo} />
              <div className="divider" />
              <Item label="Find" shortcut="Ctrl+F" onClick={props.onFind} />
              <Item label="Replace" shortcut="Ctrl+H" onClick={props.onReplace} />
              <div className="divider" />
              <Item label="Name Manager" onClick={props.onNameManager} />
              <Item label="Sheet Protection" onClick={props.onSheetProtection} />
            </div>
          )}
        </div>

        <div ref={refs.Insert} className="menubar-group">
          <MenuButton name="Insert" />
          {openMenu === "Insert" && (
            <div className="menu">
              <Item label="Chart" onClick={props.onChartDialog} />
              <Item label="New Sheet" onClick={props.onNewSheet} />
            </div>
          )}
        </div>

        <div ref={refs.View} className="menubar-group">
          <MenuButton name="View" />
          {openMenu === "View" && (
            <div className="menu">
              <Item label="Print Preview" onClick={props.onPrint} />
            </div>
          )}
        </div>

        <div ref={refs.Format} className="menubar-group">
          <MenuButton name="Format" />
          {openMenu === "Format" && (
            <div className="menu">
              <Item label="Format Cells" onClick={props.onFormatCells} />
            </div>
          )}
        </div>

        <div ref={refs.Data} className="menubar-group">
          <MenuButton name="Data" />
          {openMenu === "Data" && (
            <div className="menu">
              <Item label="Sort" onClick={props.onSort} />
              <Item label="Filter" onClick={props.onFilter} />
            </div>
          )}
        </div>

        <div ref={refs.Help} className="menubar-group">
          <MenuButton name="Help" />
          {openMenu === "Help" && (
            <div className="menu">
              <Item label="Docs" onClick={() => window.open("https://docs.google.com/spreadsheets/d/1_s_QT25JXy_wy-b-4_f-I_f-s_V-f-s_V-f-s_V-f-s_V/edit?usp=sharing", "_blank")} />
              <Item label="About" onClick={() => alert("Spreadsheet App v1.0")} />
            </div>
          )}
        </div>
      </div>
    </div>
  );
}
