import { useState, useEffect } from "react";

interface FormulaBarProps {
  cellRef: string;
  value: string;
  formula?: string;
  isFormula: boolean;
  onValueChange: (value: string) => void;
  onSubmit: () => void;
}

export default function FormulaBar({
  cellRef,
  value,
  formula,
  isFormula,
  onValueChange,
  onSubmit,
}: FormulaBarProps) {
  const [editValue, setEditValue] = useState("");

  useEffect(() => {
    // Show formula if it's a formula cell, otherwise show value
    setEditValue(isFormula && formula ? formula : value);
  }, [value, formula, isFormula, cellRef]);

  const handleKeyDown = (e: React.KeyboardEvent) => {
    if (e.key === "Enter") {
      onSubmit();
    } else if (e.key === "Escape") {
      setEditValue(isFormula && formula ? formula : value);
    }
  };

  return (
    <div className="formula-bar">
      <div className="cell-ref">{cellRef}</div>
      <input
        type="text"
        className="formula-input"
        value={editValue}
        onChange={(e) => {
          setEditValue(e.target.value);
          onValueChange(e.target.value);
        }}
        onKeyDown={handleKeyDown}
        placeholder="Enter value or formula (start with =)"
      />
    </div>
  );
}
