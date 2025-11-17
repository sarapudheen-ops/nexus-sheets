import { useState, useEffect } from "react";
import { invoke } from "@tauri-apps/api/core";
import {
  CellFormat,
  TextFormat,
  Alignment,
  HorizontalAlignment,
  VerticalAlignment,
  NumberFormat,
} from "../types";
import { ActionIcon, ColorInput, SegmentedControl, Select, Switch, Tooltip, Group } from "@mantine/core";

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
  const [fontSize, setFontSize] = useState("12");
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
          setFontSize(format.text_format.font_size?.toString() || "12");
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
      font_size: Number(fontSize),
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

  useEffect(() => {
    if(selectedCell) {
      applyFormat();
    }
  }, [fontFamily, fontSize, bold, italic, underline, fontColor, backgroundColor, horizontalAlign, verticalAlign, numberFormat, wrapText]);

  return (
    <div style={{ padding: '10px' }}>
      <Group>
        <Select
          label="Font"
          value={fontFamily}
          onChange={(value) => setFontFamily(value || "Arial")}
          data={["Arial", "Times New Roman", "Courier New", "Verdana", "Georgia"]}
        />
        <Select
          label="Size"
          value={fontSize}
          onChange={(value) => setFontSize(value || "12")}
          data={["8", "9", "10", "11", "12", "14", "16", "18", "20", "24", "28", "32"]}
        />
      </Group>
      <Group>
        <Tooltip label="Bold">
          <ActionIcon variant={bold ? "filled" : "default"} onClick={() => setBold(!bold)}>
            <p style={{ fontWeight: 'bold' }}>B</p>
          </ActionIcon>
        </Tooltip>
        <Tooltip label="Italic">
          <ActionIcon variant={italic ? "filled" : "default"} onClick={() => setItalic(!italic)}>
            <p style={{ fontStyle: 'italic' }}>I</p>
          </ActionIcon>
        </Tooltip>
        <Tooltip label="Underline">
          <ActionIcon variant={underline ? "filled" : "default"} onClick={() => setUnderline(!underline)}>
            <p style={{ textDecoration: 'underline' }}>U</p>
          </ActionIcon>
        </Tooltip>
      </Group>
      <Group>
        <ColorInput label="Font Color" value={fontColor} onChange={setFontColor} />
        <ColorInput label="Background Color" value={backgroundColor} onChange={setBackgroundColor} />
      </Group>
      <Group>
        <SegmentedControl
          value={horizontalAlign}
          onChange={(value) => setHorizontalAlign(value as HorizontalAlignment)}
          data={[
            { label: 'Left', value: 'Left' },
            { label: 'Center', value: 'Center' },
            { label: 'Right', value: 'Right' },
          ]}
        />
      </Group>
      <Select
        label="Number Format"
        value={numberFormat}
        onChange={(value) => setNumberFormat(value || "General")}
        data={["General", "Number", "Currency", "Percentage", "Scientific"]}
      />
      <Group>
        <Switch
          checked={wrapText}
          onChange={(event) => setWrapText(event.currentTarget.checked)}
          label="Wrap Text"
        />
        <Switch
          checked={cellLocked}
          onChange={toggleCellLock}
          label="Lock Cell"
        />
      </Group>
    </div>
  );
}
