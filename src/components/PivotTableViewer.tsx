import React, { useState, useCallback, useEffect } from 'react';
import { invoke } from '@tauri-apps/api/tauri';
import { Button } from './ui/Button';
import { LoadingSpinner } from './ui/LoadingSpinner';
import { useToast } from '../hooks/useToast';

interface PivotCalculationResult {
  headers: string[];
  data: string[][];
  row_totals: string[];
  column_totals: string[];
  grand_total: string;
  success: boolean;
  error?: string;
}

interface PivotTable {
  id: string;
  name: string;
  source_range: string;
  row_fields: any[];
  column_fields: any[];
  value_fields: any[];
  filter_fields: any[];
  row_count: number;
  col_count: number;
  calculated_data: string[][];
  position: [number, number];
}

interface PivotTableViewerProps {
  pivotTable: PivotTable;
  sheetId: string;
  onRefresh?: () => void;
  onDelete?: () => void;
  onEdit?: () => void;
}

export const PivotTableViewer: React.FC<PivotTableViewerProps> = ({
  pivotTable,
  sheetId,
  onRefresh,
  onDelete,
  onEdit,
}) => {
  const [calculationResult, setCalculationResult] = useState<PivotCalculationResult | null>(null);
  const [isLoading, setIsLoading] = useState(false);
  const [isExpanded, setIsExpanded] = useState(true);
  const { showToast } = useToast();

  // Calculate pivot table data
  const calculatePivotTable = useCallback(async () => {
    try {
      setIsLoading(true);
      const result = await invoke<PivotCalculationResult>('calculate_pivot_table', {
        sheetId,
        pivotTableId: pivotTable.id,
      });
      
      if (result.success) {
        setCalculationResult(result);
      } else {
        showToast(`Calculation failed: ${result.error}`, 'error');
      }
    } catch (error) {
      showToast(`Failed to calculate pivot table: ${error}`, 'error');
    } finally {
      setIsLoading(false);
    }
  }, [sheetId, pivotTable.id, showToast]);

  // Refresh pivot table
  const handleRefresh = useCallback(async () => {
    await calculatePivotTable();
    onRefresh?.();
  }, [calculatePivotTable, onRefresh]);

  // Export to new sheet
  const exportToSheet = useCallback(async () => {
    if (!calculationResult) return;

    try {
      await invoke('export_pivot_to_sheet', {
        sheetId,
        pivotTableId: pivotTable.id,
        newSheetName: `${pivotTable.name} - Results`,
      });
      showToast('Pivot table exported to new sheet', 'success');
    } catch (error) {
      showToast(`Failed to export: ${error}`, 'error');
    }
  }, [calculationResult, sheetId, pivotTable.id, pivotTable.name, showToast]);

  // Load data on mount
  useEffect(() => {
    calculatePivotTable();
  }, [calculatePivotTable]);

  if (isLoading && !calculationResult) {
    return (
      <div className="border border-gray-300 dark:border-gray-600 rounded-lg p-4 bg-white dark:bg-gray-800">
        <div className="flex items-center justify-center h-32">
          <LoadingSpinner size="md" />
        </div>
      </div>
    );
  }

  return (
    <div className="border border-gray-300 dark:border-gray-600 rounded-lg bg-white dark:bg-gray-800 shadow-sm">
      {/* Header */}
      <div className="flex items-center justify-between p-4 border-b border-gray-200 dark:border-gray-700">
        <div className="flex items-center gap-3">
          <button
            onClick={() => setIsExpanded(!isExpanded)}
            className="text-gray-500 hover:text-gray-700 dark:text-gray-400 dark:hover:text-gray-200"
          >
            <svg
              className={`w-5 h-5 transition-transform ${isExpanded ? 'rotate-90' : ''}`}
              fill="none"
              stroke="currentColor"
              viewBox="0 0 24 24"
            >
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M9 5l7 7-7 7" />
            </svg>
          </button>
          <h3 className="font-medium text-gray-900 dark:text-gray-100">{pivotTable.name}</h3>
          <span className="text-sm text-gray-500 dark:text-gray-400">
            ({pivotTable.source_range})
          </span>
        </div>
        
        <div className="flex items-center gap-2">
          <Button
            size="sm"
            variant="outline"
            onClick={handleRefresh}
            disabled={isLoading}
          >
            {isLoading ? <LoadingSpinner size="sm" /> : 'Refresh'}
          </Button>
          
          {calculationResult && (
            <Button
              size="sm"
              variant="outline"
              onClick={exportToSheet}
            >
              Export
            </Button>
          )}
          
          {onEdit && (
            <Button
              size="sm"
              variant="outline"
              onClick={onEdit}
            >
              Edit
            </Button>
          )}
          
          {onDelete && (
            <Button
              size="sm"
              variant="danger"
              onClick={onDelete}
            >
              Delete
            </Button>
          )}
        </div>
      </div>

      {/* Content */}
      {isExpanded && (
        <div className="p-4">
          {calculationResult ? (
            <div className="space-y-4">
              {/* Field Summary */}
              <div className="grid grid-cols-2 md:grid-cols-4 gap-4 text-sm">
                <div>
                  <span className="font-medium text-gray-700 dark:text-gray-300">Rows:</span>
                  <div className="text-gray-600 dark:text-gray-400">
                    {pivotTable.row_fields.map(f => f.name).join(', ') || 'None'}
                  </div>
                </div>
                <div>
                  <span className="font-medium text-gray-700 dark:text-gray-300">Columns:</span>
                  <div className="text-gray-600 dark:text-gray-400">
                    {pivotTable.column_fields.map(f => f.name).join(', ') || 'None'}
                  </div>
                </div>
                <div>
                  <span className="font-medium text-gray-700 dark:text-gray-300">Values:</span>
                  <div className="text-gray-600 dark:text-gray-400">
                    {pivotTable.value_fields.map(f => f.display_name).join(', ')}
                  </div>
                </div>
                <div>
                  <span className="font-medium text-gray-700 dark:text-gray-300">Filters:</span>
                  <div className="text-gray-600 dark:text-gray-400">
                    {pivotTable.filter_fields.map(f => f.name).join(', ') || 'None'}
                  </div>
                </div>
              </div>

              {/* Pivot Table Data */}
              <div className="overflow-auto max-h-96 border border-gray-200 dark:border-gray-600 rounded">
                <table className="min-w-full divide-y divide-gray-200 dark:divide-gray-600">
                  {/* Headers */}
                  <thead className="bg-gray-50 dark:bg-gray-700 sticky top-0">
                    <tr>
                      {calculationResult.headers.map((header, index) => (
                        <th
                          key={index}
                          className="px-3 py-2 text-left text-xs font-medium text-gray-500 dark:text-gray-300 uppercase tracking-wider border-r border-gray-200 dark:border-gray-600 last:border-r-0"
                        >
                          {header}
                        </th>
                      ))}
                    </tr>
                  </thead>
                  
                  {/* Data Rows */}
                  <tbody className="bg-white dark:bg-gray-800 divide-y divide-gray-200 dark:divide-gray-600">
                    {calculationResult.data.map((row, rowIndex) => (
                      <tr
                        key={rowIndex}
                        className={rowIndex % 2 === 0 ? 'bg-white dark:bg-gray-800' : 'bg-gray-50 dark:bg-gray-700'}
                      >
                        {row.map((cell, cellIndex) => (
                          <td
                            key={cellIndex}
                            className={`px-3 py-2 text-sm border-r border-gray-200 dark:border-gray-600 last:border-r-0 ${
                              cellIndex === 0 
                                ? 'font-medium text-gray-900 dark:text-gray-100' 
                                : 'text-gray-700 dark:text-gray-300 text-right'
                            }`}
                          >
                            {cell}
                          </td>
                        ))}
                      </tr>
                    ))}
                    
                    {/* Column Totals */}
                    {calculationResult.column_totals.length > 0 && (
                      <tr className="bg-gray-100 dark:bg-gray-600 font-medium">
                        {calculationResult.column_totals.map((total, index) => (
                          <td
                            key={index}
                            className={`px-3 py-2 text-sm border-r border-gray-200 dark:border-gray-500 last:border-r-0 ${
                              index === 0 
                                ? 'text-gray-900 dark:text-gray-100' 
                                : 'text-gray-800 dark:text-gray-200 text-right'
                            }`}
                          >
                            {total}
                          </td>
                        ))}
                      </tr>
                    )}
                  </tbody>
                </table>
              </div>

              {/* Summary Stats */}
              <div className="flex justify-between items-center text-sm text-gray-600 dark:text-gray-400 pt-2 border-t border-gray-200 dark:border-gray-700">
                <div>
                  Rows: {calculationResult.data.length} | 
                  Columns: {calculationResult.headers.length}
                </div>
                <div className="font-medium">
                  Grand Total: {calculationResult.grand_total}
                </div>
              </div>
            </div>
          ) : (
            <div className="text-center py-8 text-gray-500 dark:text-gray-400">
              No data available. Click Refresh to calculate.
            </div>
          )}
        </div>
      )}
    </div>
  );
};

export default PivotTableViewer;
