import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { Modal, Button, NumberInput, TextInput } from '@mantine/core';

interface FilterDialogProps {
  isOpen: boolean;
  onClose: () => void;
  onFilterApplied: () => void;
  sheetId: string;
  selection: {
    start: { row: number; col: number };
    end: { row: number; col: number };
  };
}

export default function FilterDialog({ isOpen, onClose, onFilterApplied, sheetId, selection }: FilterDialogProps) {
  const [column, setColumn] = useState(selection.start.col);
  const [criteria, setCriteria] = useState("");

  const handleFilter = async () => {
    try {
      await invoke("apply_filter", {
        sheetId,
        startRow: selection.start.row,
        endRow: selection.end.row,
        criteria: {
          column: column,
          value: criteria,
        },
      });
      onFilterApplied();
    } catch (error) {
      console.error("Failed to apply filter:", error);
    }
  };

  const handleClearFilter = async () => {
    try {
      await invoke("clear_filter", { sheetId });
      onFilterApplied();
    } catch (error) {
      console.error("Failed to clear filter:", error);
    }
  };

  return (
    <Modal opened={isOpen} onClose={onClose} title="Filter">
      <NumberInput
        label="Filter column"
        value={column}
        onChange={(value) => setColumn(Number(value))}
        min={selection.start.col}
        max={selection.end.col}
      />
      <TextInput
        label="Criteria (contains)"
        value={criteria}
        onChange={(event) => setCriteria(event.currentTarget.value)}
      />
      <Button onClick={handleFilter} style={{ marginTop: '1rem' }}>Filter</Button>
      <Button onClick={handleClearFilter} style={{ marginTop: '1rem', marginLeft: '1rem' }}>Clear Filter</Button>
    </Modal>
  );
}
