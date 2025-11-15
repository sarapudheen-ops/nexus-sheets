import React, { useState, useEffect } from 'react';
import { invoke } from '@tauri-apps/api/core';

interface CellFormat {
  font?: {
    family?: string;
    size?: number;
    bold?: boolean;
    italic?: boolean;
    underline?: boolean;
    color?: string;
  };
}

interface FontGroupProps {
  sheetId: string;
  selectedCell: { row: number; col: number } | null;
  onFormatApplied: () => void;
}

const FontGroup: React.FC<FontGroupProps> = ({ sheetId, selectedCell, onFormatApplied }) => {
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
        format,
      });
      onFormatApplied();
      // Refetch the format to update the UI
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

  const toggleBold = () => {
    const isCurrentlyBold = currentFormat?.font?.bold ?? false;
    applyFormat({ font: { bold: !isCurrentlyBold } });
  };

  const toggleItalic = () => {
    const isCurrentlyItalic = currentFormat?.font?.italic ?? false;
    applyFormat({ font: { italic: !isCurrentlyItalic } });
  };

  const toggleUnderline = () => {
    const isCurrentlyUnderlined = currentFormat?.font?.underline ?? false;
    applyFormat({ font: { underline: !isCurrentlyUnderlined } });
  };

  const isBold = currentFormat?.font?.bold ?? false;
  const isItalic = currentFormat?.font?.italic ?? false;
  const isUnderlined = currentFormat?.font?.underline ?? false;

  return (
    <div className="flex flex-col items-center">
      <div className="flex flex-col">
        <div className="flex items-center space-x-1">
          <select
            value={currentFormat?.font?.family ?? 'Calibri'}
            className="px-2 py-1 text-sm border border-gray-300 dark:border-gray-600 rounded-sm bg-white dark:bg-gray-700"
            onChange={(e) => applyFormat({ font: { family: e.target.value } })}
          >
            <option>Calibri</option>
            <option>Arial</option>
            <option>Times New Roman</option>
          </select>
          <select
            value={currentFormat?.font?.size ?? 11}
            className="px-2 py-1 text-sm border border-gray-300 dark:border-gray-600 rounded-sm bg-white dark:bg-gray-700"
            onChange={(e) => applyFormat({ font: { size: parseInt(e.target.value) } })}
          >
            <option>11</option>
            <option>12</option>
            <option>14</option>
          </select>
        </div>
        <div className="flex items-center space-x-1 mt-1">
          <button onClick={toggleBold} className={`p-1 font-bold hover:bg-gray-200 dark:hover:bg-gray-700 rounded ${isBold ? 'bg-gray-300 dark:bg-gray-600' : ''}`}>B</button>
          <button onClick={toggleItalic} className={`p-1 italic hover:bg-gray-200 dark:hover:bg-gray-700 rounded ${isItalic ? 'bg-gray-300 dark:bg-gray-600' : ''}`}>I</button>
          <button onClick={toggleUnderline} className={`p-1 underline hover:bg-gray-200 dark:hover:bg-gray-700 rounded ${isUnderlined ? 'bg-gray-300 dark:bg-gray-600' : ''}`}>U</button>
          <input
            type="color"
            value={currentFormat?.font?.color ?? '#000000'}
            className="p-1 h-6 w-6"
            onChange={(e) => applyFormat({ font: { color: e.target.value } })}
          />
        </div>
      </div>
      <span className="text-xs mt-1">Font</span>
    </div>
  );
};

export default FontGroup;
