import { useState, useEffect } from "react";
import { invoke } from "@tauri-apps/api/tauri";
import {
  CellFormat,
  TextFormat,
  Alignment,
  HorizontalAlignment,
  VerticalAlignment,
  NumberFormat,
} from "../types";

interface FormatToolbarProps {
  sheetId: string;
  selectedCell: { row: number; col: number } | null;
  onFormatApplied?: () => void;
}

export default function FormatToolbar({
  sheetId,
  selectedCell,
  onFormatApplied,
}: FormatToolbarProps) {
  const [_currentFormat, setCurrentFormat] = useState<CellFormat | null>(null);
  const [fontFamily, setFontFamily] = useState("Arial");
  const [fontSize, setFontSize] = useState(12);
  const [fontColor, setFontColor] = useState("#000000");
  const [backgroundColor, setBackgroundColor] = useState("#ffffff");
  const [bold, setBold] = useState(false);
  const [italic, setItalic] = useState(false);
  const [underline, setUnderline] = useState(false);
  const [horizontalAlign, setHorizontalAlign] =
    useState<HorizontalAlignment>("Left");
  const [verticalAlign, setVerticalAlign] = useState<VerticalAlignment>("Top");
  const [numberFormat, setNumberFormat] = useState<string>("General");
  const [wrapText, setWrapText] = useState(false);
  const [cellLocked, setCellLocked] = useState(false);

  useEffect(() => {
    if (selectedCell && sheetId) {
      loadCellFormat();
      loadCellLockedStatus();
    }
  }, [selectedCell, sheetId]);

  const loadCellLockedStatus = async () => {
    if (!selectedCell) return;

    try {
      const locked = await invoke<boolean>("get_cell_locked_status", {
        sheetId,
        row: selectedCell.row,
        col: selectedCell.col,
      });
      setCellLocked(locked);
    } catch (error) {
      console.error("Failed to load cell locked status:", error);
      // Default to unlocked if there's an error
      setCellLocked(false);
    }
  };

  const loadCellFormat = async () => {
    if (!selectedCell) return;

    try {
      const format = await invoke<CellFormat | null>("get_cell_format", {
        sheetId,
        row: selectedCell.row,
        col: selectedCell.col,
      });

      if (format) {
        setCurrentFormat(format);
        if (format.text_format) {
          setFontFamily(format.text_format.font_family || "Arial");
          setFontSize(format.text_format.font_size || 12);
          setFontColor(format.text_format.color || "#000000");
          setBold(format.text_format.bold);
          setItalic(format.text_format.italic);
          setUnderline(format.text_format.underline);
        }
        if (format.background) {
          setBackgroundColor(format.background);
        }
        if (format.alignment) {
          setHorizontalAlign(format.alignment.horizontal);
          setVerticalAlign(format.alignment.vertical);
        }
        setWrapText(format.wrap_text || false);
      }
    } catch (error) {
      console.error("Failed to load cell format:", error);
    }
  };

  const applyFormat = async () => {
    if (!selectedCell) return;

    const textFormat: TextFormat = {
      font_family: fontFamily,
      font_size: fontSize,
      color: fontColor,
      bold,
      italic,
      underline,
    };

    const alignment: Alignment = {
      horizontal: horizontalAlign,
      vertical: verticalAlign,
    };

    let numFormat: NumberFormat | undefined;
    switch (numberFormat) {
      case "General":
        numFormat = { General: null };
        break;
      case "Number":
        numFormat = { Number: { decimals: 2, thousands_sep: true } };
        break;
      case "Currency":
        numFormat = { Currency: { symbol: "$", decimals: 2 } };
        break;
      case "Percentage":
        numFormat = { Percentage: { decimals: 2 } };
        break;
      case "Scientific":
        numFormat = { Scientific: { decimals: 2 } };
        break;
    }

    const format: CellFormat = {
      text_format: textFormat,
      alignment,
      background: backgroundColor,
      number_format: numFormat,
      wrap_text: wrapText,
    };

    try {
      await invoke("format_cell", {
        sheetId,
        row: selectedCell.row,
        col: selectedCell.col,
        format,
      });

      if (onFormatApplied) {
        onFormatApplied();
      }
    } catch (error) {
      console.error("Failed to apply format:", error);
      alert(`Error: ${error}`);
    }
  };

  const toggleCellLock = async () => {
    if (!selectedCell) return;

    try {
      const newLockedState = await invoke<boolean>("toggle_cell_lock", {
        sheetId,
        row: selectedCell.row,
        col: selectedCell.col,
      });
      setCellLocked(newLockedState);
      
      if (onFormatApplied) {
        onFormatApplied();
      }
    } catch (error) {
      console.error("Failed to toggle cell lock:", error);
      alert(`Error: ${error}`);
    }
  };

  return (
    <div className="format-toolbar">
      <div className="toolbar-section">
        <label>Font:</label>
        <select
          value={fontFamily}
          onChange={(e) => setFontFamily(e.target.value)}
        >
          <option value="Arial">Arial</option>
          <option value="Times New Roman">Times New Roman</option>
          <option value="Courier New">Courier New</option>
          <option value="Verdana">Verdana</option>
          <option value="Georgia">Georgia</option>
        </select>

        <select
          value={fontSize}
          onChange={(e) => setFontSize(Number(e.target.value))}
        >
          {[8, 9, 10, 11, 12, 14, 16, 18, 20, 24, 28, 32].map((size) => (
            <option key={size} value={size}>
              {size}
            </option>
          ))}
        </select>
      </div>

      <div className="toolbar-section">
        <button
          className={`toolbar-btn ${bold ? "active" : ""}`}
          onClick={() => setBold(!bold)}
          title="Bold"
        >
          <strong>B</strong>
        </button>
        <button
          className={`toolbar-btn ${italic ? "active" : ""}`}
          onClick={() => setItalic(!italic)}
          title="Italic"
        >
          <em>I</em>
        </button>
        <button
          className={`toolbar-btn ${underline ? "active" : ""}`}
          onClick={() => setUnderline(!underline)}
          title="Underline"
        >
          <u>U</u>
        </button>
      </div>

      <div className="toolbar-section">
        <label>Color:</label>
        <input
          type="color"
          value={fontColor}
          onChange={(e) => setFontColor(e.target.value)}
          title="Font Color"
        />
        <label>Background:</label>
        <input
          type="color"
          value={backgroundColor}
          onChange={(e) => setBackgroundColor(e.target.value)}
          title="Background Color"
        />
      </div>

      <div className="toolbar-section">
        <button
          className={`toolbar-btn ${horizontalAlign === "Left" ? "active" : ""}`}
          onClick={() => setHorizontalAlign("Left")}
          title="Align Left"
        >
          ⬅
        </button>
        <button
          className={`toolbar-btn ${horizontalAlign === "Center" ? "active" : ""}`}
          onClick={() => setHorizontalAlign("Center")}
          title="Align Center"
        >
          ↔
        </button>
        <button
          className={`toolbar-btn ${horizontalAlign === "Right" ? "active" : ""}`}
          onClick={() => setHorizontalAlign("Right")}
          title="Align Right"
        >
          ➡
        </button>
      </div>

      <div className="toolbar-section">
        <label>Number Format:</label>
        <select
          value={numberFormat}
          onChange={(e) => setNumberFormat(e.target.value)}
        >
          <option value="General">General</option>
          <option value="Number">Number</option>
          <option value="Currency">Currency</option>
          <option value="Percentage">Percentage</option>
          <option value="Scientific">Scientific</option>
        </select>
      </div>

      <div className="toolbar-section">
        <label>
          <input
            type="checkbox"
            checked={wrapText}
            onChange={(e) => setWrapText(e.target.checked)}
          />
          Wrap Text
        </label>
      </div>

      <div className="toolbar-section">
        <label>
          <input
            type="checkbox"
            checked={cellLocked}
            onChange={toggleCellLock}
          />
          Lock Cell
        </label>
      </div>

      <div className="toolbar-section">
        <button className="apply-btn" onClick={applyFormat}>
          Apply Format
        </button>
      </div>
    </div>
  );
}
