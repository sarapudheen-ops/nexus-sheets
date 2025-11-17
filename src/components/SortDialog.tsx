import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { Modal, Button, NumberInput, Select } from '@mantine/core';

interface SortDialogProps {
  isOpen: boolean;
  onClose: () => void;
  onSortApplied: () => void;
  sheetId: string;
  selection: {
    start: { row: number; col: number };
    end: { row: number; col: number };
  };
}

export default function SortDialog({ isOpen, onClose, onSortApplied, sheetId, selection }: SortDialogProps) {
  const [column, setColumn] = useState(selection.start.col);
  const [direction, setDirection] = useState<"asc" | "desc">("asc");

  const handleSort = async () => {
    try {
      await invoke("sort_range", {
        sheetId,
        startRow: selection.start.row,
        startCol: selection.start.col,
        endRow: selection.end.row,
        endCol: selection.end.col,
        criteria: {
          column: column,
          order: direction,
        },
      });
      onSortApplied();
    } catch (error) {
      console.error("Failed to sort range:", error);
    }
  };

  return (
    <Modal opened={isOpen} onClose={onClose} title="Sort Range">
      <NumberInput
        label="Sort by column"
        value={column}
        onChange={(value) => setColumn(Number(value))}
        min={selection.start.col}
        max={selection.end.col}
      />
      <Select
        label="Direction"
        value={direction}
        onChange={(value) => setDirection(value as "asc" | "desc")}
        data={[
          { value: 'asc', label: 'Ascending' },
          { value: 'desc', label: 'Descending' },
        ]}
      />
      <Button onClick={handleSort} style={{ marginTop: '1rem' }}>Sort</Button>
    </Modal>
  );
}
