import { useState, useEffect, useRef } from "react";
import { TextInput, Kbd, Group, Loader } from '@mantine/core';

interface FormulaBarProps {
  cellRef: string;
  value: string;
  formula?: string;
  isFormula: boolean;
  onValueChange: (value: string) => void;
  onSubmit: () => void;
  loading?: boolean;
  error?: string;
}

export default function FormulaBar({
  cellRef,
  value,
  formula,
  isFormula,
  onValueChange,
  onSubmit,
  loading = false,
  error
}: FormulaBarProps) {
  const [editValue, setEditValue] = useState("");
  const inputRef = useRef<HTMLInputElement>(null);

  useEffect(() => {
    // Show formula if it's a formula cell, otherwise show value
    setEditValue(isFormula && formula ? formula : value);
  }, [value, formula, isFormula, cellRef]);

  const handleKeyDown = (e: React.KeyboardEvent) => {
    if (e.key === "Enter") {
      e.preventDefault();
      onSubmit();
    } else if (e.key === "Escape") {
      e.preventDefault();
      setEditValue(isFormula && formula ? formula : value);
      inputRef.current?.blur();
    }
  };

  return (
    <Group>
      <Kbd>{cellRef || 'A1'}</Kbd>
      <TextInput
        ref={inputRef}
        style={{ flex: 1 }}
        value={editValue}
        onChange={(e) => {
          setEditValue(e.target.value);
          onValueChange(e.target.value);
        }}
        onKeyDown={handleKeyDown}
        placeholder="Enter value or formula (start with =)"
        disabled={loading}
        error={error}
        rightSection={loading ? <Loader size="xs" /> : null}
      />
    </Group>
  );
}
