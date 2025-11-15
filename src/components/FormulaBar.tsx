import { useState, useEffect, useRef } from "react";
import { theme } from '../theme';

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
  const [isFocused, setIsFocused] = useState(false);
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
    } else if (e.key === "F2") {
      e.preventDefault();
      // F2 to edit - focus the input if not already focused
      if (!isFocused) {
        inputRef.current?.focus();
      }
    }
  };

  const formulaBarStyles = {
    display: 'flex',
    alignItems: 'center',
    background: theme.colors.neutral[800],
    borderBottom: `1px solid ${theme.colors.neutral[700]}`,
    padding: theme.spacing[2],
    gap: theme.spacing[2],
    minHeight: '2.5rem'
  };

  const cellRefStyles = {
    minWidth: '4rem',
    padding: `${theme.spacing[2]} ${theme.spacing[3]}`,
    background: theme.colors.neutral[700],
    border: `1px solid ${theme.colors.neutral[600]}`,
    borderRadius: theme.borderRadius.base,
    color: theme.colors.neutral[300],
    fontSize: theme.typography.fontSize.sm,
    fontWeight: theme.typography.fontWeight.medium,
    textAlign: 'center' as const,
    fontFamily: theme.typography.fontFamily.mono.join(', ')
  };

  const inputWrapperStyles = {
    flex: 1,
    position: 'relative' as const,
    display: 'flex',
    alignItems: 'center'
  };

  const inputStyles = {
    width: '100%',
    padding: `${theme.spacing[2]} ${theme.spacing[3]}`,
    background: isFocused ? theme.colors.neutral[900] : theme.colors.neutral[800],
    border: `1px solid ${error ? theme.colors.error.main : isFocused ? theme.colors.primary[500] : theme.colors.neutral[600]}`,
    borderRadius: theme.borderRadius.base,
    color: theme.colors.neutral[100],
    fontSize: theme.typography.fontSize.sm,
    fontFamily: isFormula ? theme.typography.fontFamily.mono.join(', ') : theme.typography.fontFamily.sans.join(', '),
    outline: 'none',
    transition: 'all 0.2s ease-in-out',
    paddingRight: loading ? '2.5rem' : theme.spacing[3]
  };

  const loadingSpinnerStyles = {
    position: 'absolute' as const,
    right: theme.spacing[3],
    top: '50%',
    transform: 'translateY(-50%)',
    width: '1rem',
    height: '1rem',
    border: '2px solid transparent',
    borderTop: `2px solid ${theme.colors.primary[500]}`,
    borderRadius: '50%',
    animation: 'spin 1s linear infinite'
  };

  const errorStyles = {
    position: 'absolute' as const,
    top: '100%',
    left: 0,
    right: 0,
    marginTop: theme.spacing[1],
    padding: theme.spacing[2],
    background: theme.colors.error.bg,
    border: `1px solid ${theme.colors.error.main}`,
    borderRadius: theme.borderRadius.base,
    color: theme.colors.error.light,
    fontSize: theme.typography.fontSize.xs,
    zIndex: 10
  };

  return (
    <div style={formulaBarStyles}>
      <div style={cellRefStyles} title={`Selected cell: ${cellRef}`}>
        {cellRef || 'A1'}
      </div>
      <div style={inputWrapperStyles}>
        <input
          ref={inputRef}
          type="text"
          style={inputStyles}
          value={editValue}
          onChange={(e) => {
            setEditValue(e.target.value);
            onValueChange(e.target.value);
          }}
          onKeyDown={handleKeyDown}
          onFocus={() => setIsFocused(true)}
          onBlur={() => setIsFocused(false)}
          placeholder="Enter value or formula (start with =)"
          disabled={loading}
          aria-label="Formula bar input"
          aria-describedby={error ? 'formula-error' : undefined}
          spellCheck={false}
        />
        {loading && (
          <div style={loadingSpinnerStyles} aria-hidden="true" />
        )}
        {error && (
          <div id="formula-error" style={errorStyles} role="alert">
            {error}
          </div>
        )}
      </div>
    </div>
  );
}
