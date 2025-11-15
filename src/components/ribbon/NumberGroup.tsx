import React, { useState, useEffect } from 'react';
import { invoke } from '@tauri-apps/api/core';

interface CellFormat {
  number?: {
    category?: string;
  };
}

interface NumberGroupProps {
  sheetId: string;
  selectedCell: { row: number; col: number } | null;
  onFormatApplied: () => void;
}

const NumberGroup: React.FC<NumberGroupProps> = ({ sheetId, selectedCell, onFormatApplied }) => {
  const [currentFormat, setCurrentFormat] = useState<CellFormat | null>(null);

  useEffect(() => {
    const fetchCellFormat = async () => {
      if (selectedCell) {
        try {
          const format = await invoke<CellFormat | null>("get_cell_format", {
            sheetId,
            row: selectedCell.row,
            col: selectedCell.col,
          });
          setCurrentFormat(format);
        } catch (error) {
          console.error("Failed to get cell format:", error);
          setCurrentFormat(null);
        }
      } else {
        setCurrentFormat(null);
      }
    };
    fetchCellFormat();
  }, [sheetId, selectedCell]);

  const applyFormat = async (format: object) => {
    if (!selectedCell) return;
    try {
      await invoke("set_cell_format", {
        sheetId,
        row: selectedCell.row,
        col: selectedCell.col,
        format: { number: format },
      });
      onFormatApplied();
      const newFormat = await invoke<CellFormat | null>("get_cell_format", {
        sheetId,
        row: selectedCell.row,
        col: selectedCell.col,
      });
      setCurrentFormat(newFormat);
    } catch (error) {
      console.error("Failed to apply format:", error);
    }
  };

  // Placeholder functions for features requiring new commands
  const handleCommaStyle = () => console.log("Comma Style clicked");
  const handleIncreaseDecimal = () => console.log("Increase Decimal clicked");
  const handleDecreaseDecimal = () => console.log("Decrease Decimal clicked");

  return (
    <div className="flex flex-col items-center">
      <div className="flex items-center space-x-1">
        <select
          value={currentFormat?.number?.category ?? 'General'}
          className="px-2 py-1 text-sm border border-gray-300 dark:border-gray-600 rounded-sm bg-white dark:bg-gray-700"
          onChange={(e) => applyFormat({ category: e.target.value })}
        >
          <option>General</option>
          <option>Number</option>
          <option>Currency</option>
          <option>Short Date</option>
          <option>Long Date</option>
          <option>Time</option>
          <option>Percentage</option>
          <option>Fraction</option>
          <option>Scientific</option>
        </select>
      </div>
       <div className="flex items-center space-x-1 mt-1">
          <button onClick={() => applyFormat({ category: 'Percentage' })} className="p-1 hover:bg-gray-200 dark:hover:bg-gray-700 rounded">%</button>
          <button onClick={() => applyFormat({ category: 'Currency' })} className="p-1 hover:bg-gray-200 dark:hover:bg-gray-700 rounded">$</button>
          <button onClick={handleCommaStyle} className="p-1 hover:bg-gray-200 dark:hover:bg-gray-700 rounded">,</button>
          <button onClick={handleIncreaseDecimal} className="p-1 hover:bg-gray-200 dark:hover:bg-gray-700 rounded">.0</button>
          <button onClick={handleDecreaseDecimal} className="p-1 hover:bg-gray-200 dark:hover:bg-gray-700 rounded">.00</button>
       </div>
      <span className="text-xs mt-1">Number</span>
    </div>
  );
};

export default NumberGroup;
