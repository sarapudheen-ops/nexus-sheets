import { useState, useEffect } from "react";
import { invoke } from "@tauri-apps/api/core";
import { CellFormat, HorizontalAlignment, VerticalAlignment } from "../types";

interface FormatCellsDialogProps {
  isOpen: boolean;
  onClose: () => void;
  sheetId: string;
  selectedCell: { row: number; col: number } | null;
  onFormatApplied: () => void;
}

export default function FormatCellsDialog({ isOpen, onClose, sheetId, selectedCell, onFormatApplied }: FormatCellsDialogProps) {
  const [activeTab, setActiveTab] = useState("font");
  const [fontBold, setFontBold] = useState(false);
  const [fontItalic, setFontItalic] = useState(false);
  const [fontUnderline, setFontUnderline] = useState(false);
  const [fontColor, setFontColor] = useState("#ffffff");
  const [backgroundColor, setBackgroundColor] = useState("#1e1e1e");
  const [horizontalAlignment, setHorizontalAlignment] = useState("left");
  const [verticalAlignment, setVerticalAlignment] = useState("top");
  const [wrapText, setWrapText] = useState(false);

  useEffect(() => {
    if (isOpen && selectedCell) {
      invoke<CellFormat>("get_cell_format", {
        sheetId,
        row: selectedCell.row,
        col: selectedCell.col,
      }).then(format => {
        setFontBold(format?.text_format?.bold || false);
        setFontItalic(format?.text_format?.italic || false);
        setFontUnderline(format?.text_format?.underline || false);
        setFontColor(format?.text_format?.color || "#ffffff");
        setBackgroundColor(format?.background || "#1e1e1e");
        setHorizontalAlignment(format?.alignment?.horizontal || "left");
        setVerticalAlignment(format?.alignment?.vertical || "top");
        setWrapText(format?.wrap_text || false);
      });
    }
  }, [isOpen, selectedCell, sheetId]);

  if (!isOpen) return null;

  const handleApply = async () => {
    if (!selectedCell) return;

    const format: CellFormat = {
      text_format: {
        bold: fontBold,
        italic: fontItalic,
        underline: fontUnderline,
        color: fontColor,
      },
      background: backgroundColor,
      alignment: {
        horizontal: horizontalAlignment as HorizontalAlignment,
        vertical: verticalAlignment as VerticalAlignment,
      },
      wrap_text: wrapText,
    };

    await invoke("set_cell_format", {
      sheetId,
      row: selectedCell.row,
      col: selectedCell.col,
      format,
    });
    onFormatApplied();
    onClose();
  };

  return (
    <div className="modal-overlay">
      <div className="modal">
        <div className="modal-header">
          <h2>Format Cells</h2>
          <button onClick={onClose}>&times;</button>
        </div>
        <div className="modal-body">
          <div className="tabs">
            <button className={activeTab === "font" ? "active" : ""} onClick={() => setActiveTab("font")}>Font</button>
            <button className={activeTab === "alignment" ? "active" : ""} onClick={() => setActiveTab("alignment")}>Alignment</button>
          </div>
          <div className="tab-content">
            {activeTab === "font" && (
              <div>
                <label>
                  <input type="checkbox" checked={fontBold} onChange={(e) => setFontBold(e.target.checked)} /> Bold
                </label>
                <label>
                  <input type="checkbox" checked={fontItalic} onChange={(e) => setFontItalic(e.target.checked)} /> Italic
                </label>
                <label>
                  <input type="checkbox" checked={fontUnderline} onChange={(e) => setFontUnderline(e.target.checked)} /> Underline
                </label>
                <label>
                  Font Color: <input type="color" value={fontColor} onChange={(e) => setFontColor(e.target.value)} />
                </label>
                <label>
                  Background Color: <input type="color" value={backgroundColor} onChange={(e) => setBackgroundColor(e.target.value)} />
                </label>
              </div>
            )}
            {activeTab === "alignment" && (
              <div>
                <label>
                  Horizontal:
                  <select value={horizontalAlignment} onChange={(e) => setHorizontalAlignment(e.target.value)}>
                    <option value="left">Left</option>
                    <option value="center">Center</option>
                    <option value="right">Right</option>
                  </select>
                </label>
                <label>
                  Vertical:
                  <select value={verticalAlignment} onChange={(e) => setVerticalAlignment(e.target.value)}>
                    <option value="top">Top</option>
                    <option value="middle">Middle</option>
                    <option value="bottom">Bottom</option>
                  </select>
                </label>
                <label>
                  <input type="checkbox" checked={wrapText} onChange={(e) => setWrapText(e.target.checked)} /> Wrap Text
                </label>
              </div>
            )}
          </div>
        </div>
        <div className="modal-footer">
          <button onClick={onClose}>Cancel</button>
          <button onClick={handleApply}>Apply</button>
        </div>
      </div>
    </div>
  );
}
