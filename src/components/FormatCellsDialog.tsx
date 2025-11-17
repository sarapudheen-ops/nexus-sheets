import { useState, useEffect } from "react";
import { invoke } from "@tauri-apps/api/core";
import { CellFormat, HorizontalAlignment, VerticalAlignment } from "../types";
import { Modal, Button, Checkbox, ColorInput, Select, Tabs, Group } from '@mantine/core';

interface FormatCellsDialogProps {
  isOpen: boolean;
  onClose: () => void;
  sheetId: string;
  selectedCell: { row: number; col: number } | null;
  onFormatApplied: () => void;
}

export default function FormatCellsDialog({ isOpen, onClose, sheetId, selectedCell, onFormatApplied }: FormatCellsDialogProps) {
  const [fontBold, setFontBold] = useState(false);
  const [fontItalic, setFontItalic] = useState(false);
  const [fontUnderline, setFontUnderline] = useState(false);
  const [fontColor, setFontColor] = useState("#ffffff");
  const [backgroundColor, setBackgroundColor] = useState("#1e1e1e");
  const [horizontalAlignment, setHorizontalAlignment] = useState<HorizontalAlignment>("Left");
  const [verticalAlignment, setVerticalAlignment] = useState<VerticalAlignment>("Top");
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
        setHorizontalAlignment(format?.alignment?.horizontal || "Left");
        setVerticalAlignment(format?.alignment?.vertical || "Top");
        setWrapText(format?.wrap_text || false);
      });
    }
  }, [isOpen, selectedCell, sheetId]);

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
        horizontal: horizontalAlignment,
        vertical: verticalAlignment,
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
    <Modal opened={isOpen} onClose={onClose} title="Format Cells">
      <Tabs defaultValue="font">
        <Tabs.List>
          <Tabs.Tab value="font">Font</Tabs.Tab>
          <Tabs.Tab value="alignment">Alignment</Tabs.Tab>
        </Tabs.List>

        <Tabs.Panel value="font" pt="xs">
          <Checkbox checked={fontBold} onChange={(e) => setFontBold(e.currentTarget.checked)} label="Bold" />
          <Checkbox checked={fontItalic} onChange={(e) => setFontItalic(e.currentTarget.checked)} label="Italic" />
          <Checkbox checked={fontUnderline} onChange={(e) => setFontUnderline(e.currentTarget.checked)} label="Underline" />
          <ColorInput label="Font Color" value={fontColor} onChange={setFontColor} />
          <ColorInput label="Background Color" value={backgroundColor} onChange={setBackgroundColor} />
        </Tabs.Panel>

        <Tabs.Panel value="alignment" pt="xs">
          <Select
            label="Horizontal"
            value={horizontalAlignment}
            onChange={(value) => setHorizontalAlignment(value as HorizontalAlignment)}
            data={['Left', 'Center', 'Right']}
          />
          <Select
            label="Vertical"
            value={verticalAlignment}
            onChange={(value) => setVerticalAlignment(value as VerticalAlignment)}
            data={['Top', 'Middle', 'Bottom']}
          />
          <Checkbox checked={wrapText} onChange={(e) => setWrapText(e.currentTarget.checked)} label="Wrap Text" />
        </Tabs.Panel>
      </Tabs>
      <Group style={{ marginTop: '1rem' }}>
        <Button onClick={onClose} variant="default">Cancel</Button>
        <Button onClick={handleApply}>Apply</Button>
      </Group>
    </Modal>
  );
}
