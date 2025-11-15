import React, { useState, useCallback, useRef } from 'react';
import { invoke } from '@tauri-apps/api/tauri';
import { Button } from './ui/Button';
import { Input } from './ui/Input';
import { Modal } from './ui/Modal';
import { LoadingSpinner } from './ui/LoadingSpinner';
import { useToast } from '../hooks/useToast';

interface PivotField {
  name: string;
  field_type: 'Row' | 'Column' | 'Value' | 'Filter';
  grouping_options: {
    date_grouping?: any;
    number_grouping?: any;
    custom_grouping?: any;
  };
  show_totals: boolean;
  sort_order: 'Ascending' | 'Descending';
}

interface ValueField {
  source_column: string;
  aggregation_type: 'Sum' | 'Count' | 'Average' | 'Min' | 'Max' | 'StdDev' | 'Var' | 'CountNumbers' | 'RunningTotal';
  display_name: string;
  number_format?: string;
  show_as?: 'Normal' | 'PercentOfRow' | 'PercentOfColumn' | 'PercentOfTotal' | 'DifferenceFrom' | 'PercentDifferenceFrom';
}

interface PivotTable {
  id: string;
  name: string;
  source_range: string;
  row_fields: PivotField[];
  column_fields: PivotField[];
  value_fields: ValueField[];
  filter_fields: PivotField[];
  row_count: number;
  col_count: number;
  calculated_data: string[][];
  position: [number, number];
}

interface PivotTableBuilderProps {
  isOpen: boolean;
  onClose: () => void;
  sheetId: string;
  onPivotTableCreated: (pivotTable: PivotTable) => void;
}

interface DragItem {
  field: string;
  type: 'available' | 'row' | 'column' | 'value' | 'filter';
  index?: number;
}

export const PivotTableBuilder: React.FC<PivotTableBuilderProps> = ({
  isOpen,
  onClose,
  sheetId,
  onPivotTableCreated,
}) => {
  const [pivotName, setPivotName] = useState('');
  const [sourceRange, setSourceRange] = useState('');
  const [availableFields, setAvailableFields] = useState<string[]>([]);
  const [rowFields, setRowFields] = useState<PivotField[]>([]);
  const [columnFields, setColumnFields] = useState<PivotField[]>([]);
  const [valueFields, setValueFields] = useState<ValueField[]>([]);
  const [filterFields, setFilterFields] = useState<PivotField[]>([]);
  const [isLoading, setIsLoading] = useState(false);
  const [draggedItem, setDraggedItem] = useState<DragItem | null>(null);
  const { showToast } = useToast();

  const dragOverRef = useRef<HTMLDivElement>(null);

  // Load available fields from source range
  const loadFields = useCallback(async () => {
    if (!sourceRange.trim()) return;

    try {
      setIsLoading(true);
      const fields = await invoke<string[]>('get_range_headers', {
        sheetId,
        range: sourceRange,
      });
      setAvailableFields(fields);
    } catch (error) {
      showToast(`Failed to load fields: ${error}`, 'error');
    } finally {
      setIsLoading(false);
    }
  }, [sourceRange, sheetId, showToast]);

  // Handle drag start
  const handleDragStart = useCallback((e: React.DragEvent, item: DragItem) => {
    setDraggedItem(item);
    e.dataTransfer.effectAllowed = 'move';
    e.dataTransfer.setData('text/plain', JSON.stringify(item));
  }, []);

  // Handle drag over
  const handleDragOver = useCallback((e: React.DragEvent) => {
    e.preventDefault();
    e.dataTransfer.dropEffect = 'move';
  }, []);

  // Handle drop
  const handleDrop = useCallback((e: React.DragEvent, targetType: 'row' | 'column' | 'value' | 'filter' | 'available') => {
    e.preventDefault();
    
    if (!draggedItem) return;

    const { field, type: sourceType, index } = draggedItem;

    // Remove from source
    if (sourceType === 'row') {
      setRowFields(prev => prev.filter((_, i) => i !== index));
    } else if (sourceType === 'column') {
      setColumnFields(prev => prev.filter((_, i) => i !== index));
    } else if (sourceType === 'value') {
      setValueFields(prev => prev.filter((_, i) => i !== index));
    } else if (sourceType === 'filter') {
      setFilterFields(prev => prev.filter((_, i) => i !== index));
    }

    // Add to target
    if (targetType === 'row') {
      const newField: PivotField = {
        name: field,
        field_type: 'Row',
        grouping_options: {},
        show_totals: true,
        sort_order: 'Ascending',
      };
      setRowFields(prev => [...prev, newField]);
    } else if (targetType === 'column') {
      const newField: PivotField = {
        name: field,
        field_type: 'Column',
        grouping_options: {},
        show_totals: true,
        sort_order: 'Ascending',
      };
      setColumnFields(prev => [...prev, newField]);
    } else if (targetType === 'value') {
      const newValueField: ValueField = {
        source_column: field,
        aggregation_type: 'Sum',
        display_name: `Sum of ${field}`,
        show_as: 'Normal',
      };
      setValueFields(prev => [...prev, newValueField]);
    } else if (targetType === 'filter') {
      const newField: PivotField = {
        name: field,
        field_type: 'Filter',
        grouping_options: {},
        show_totals: false,
        sort_order: 'Ascending',
      };
      setFilterFields(prev => [...prev, newField]);
    }

    setDraggedItem(null);
  }, [draggedItem]);

  // Update value field aggregation
  const updateValueFieldAggregation = useCallback((index: number, aggregationType: ValueField['aggregation_type']) => {
    setValueFields(prev => prev.map((field, i) => 
      i === index 
        ? { 
            ...field, 
            aggregation_type: aggregationType,
            display_name: `${aggregationType} of ${field.source_column}`
          }
        : field
    ));
  }, []);

  // Create pivot table
  const createPivotTable = useCallback(async () => {
    if (!pivotName.trim() || !sourceRange.trim()) {
      showToast('Please provide pivot table name and source range', 'error');
      return;
    }

    if (valueFields.length === 0) {
      showToast('Please add at least one value field', 'error');
      return;
    }

    try {
      setIsLoading(true);
      
      const pivotTable: PivotTable = {
        id: `pivot_${Date.now()}`,
        name: pivotName,
        source_range: sourceRange,
        row_fields: rowFields,
        column_fields: columnFields,
        value_fields: valueFields,
        filter_fields: filterFields,
        row_count: 0,
        col_count: 0,
        calculated_data: [],
        position: [0, 0],
      };

      await invoke('create_pivot_table', {
        sheetId,
        pivotTable,
      });

      onPivotTableCreated(pivotTable);
      showToast('Pivot table created successfully', 'success');
      onClose();
    } catch (error) {
      showToast(`Failed to create pivot table: ${error}`, 'error');
    } finally {
      setIsLoading(false);
    }
  }, [pivotName, sourceRange, rowFields, columnFields, valueFields, filterFields, sheetId, onPivotTableCreated, showToast, onClose]);

  // Reset form
  const resetForm = useCallback(() => {
    setPivotName('');
    setSourceRange('');
    setAvailableFields([]);
    setRowFields([]);
    setColumnFields([]);
    setValueFields([]);
    setFilterFields([]);
  }, []);

  return (
    <Modal
      isOpen={isOpen}
      onClose={onClose}
      title="Create Pivot Table"
      size="2xl"
    >
      <div className="space-y-6">
        {/* Basic Settings */}
        <div className="space-y-4">
          <Input
            label="Pivot Table Name"
            value={pivotName}
            onChange={(e) => setPivotName(e.target.value)}
            placeholder="Enter pivot table name"
          />
          
          <div className="flex gap-2">
            <Input
              label="Source Range"
              value={sourceRange}
              onChange={(e) => setSourceRange(e.target.value)}
              placeholder="e.g., A1:D100"
              className="flex-1"
            />
            <Button
              onClick={loadFields}
              disabled={!sourceRange.trim() || isLoading}
              className="mt-6"
            >
              Load Fields
            </Button>
          </div>
        </div>

        {availableFields.length > 0 && (
          <div className="grid grid-cols-2 gap-6">
            {/* Available Fields */}
            <div className="space-y-4">
              <h3 className="font-medium text-gray-900 dark:text-gray-100">Available Fields</h3>
              <div className="border border-gray-300 dark:border-gray-600 rounded-lg p-4 min-h-[200px] bg-gray-50 dark:bg-gray-800">
                {availableFields.map((field) => (
                  <div
                    key={field}
                    draggable
                    onDragStart={(e) => handleDragStart(e, { field, type: 'available' })}
                    className="bg-white dark:bg-gray-700 border border-gray-200 dark:border-gray-600 rounded px-3 py-2 mb-2 cursor-move hover:bg-gray-100 dark:hover:bg-gray-600 transition-colors"
                  >
                    {field}
                  </div>
                ))}
              </div>
            </div>

            {/* Drop Zones */}
            <div className="space-y-4">
              {/* Row Fields */}
              <div>
                <h4 className="font-medium text-gray-900 dark:text-gray-100 mb-2">Row Fields</h4>
                <div
                  onDragOver={handleDragOver}
                  onDrop={(e) => handleDrop(e, 'row')}
                  className="border-2 border-dashed border-gray-300 dark:border-gray-600 rounded-lg p-4 min-h-[80px] bg-blue-50 dark:bg-blue-900/20"
                >
                  {rowFields.map((field, index) => (
                    <div
                      key={`${field.name}-${index}`}
                      draggable
                      onDragStart={(e) => handleDragStart(e, { field: field.name, type: 'row', index })}
                      className="bg-blue-100 dark:bg-blue-800 border border-blue-200 dark:border-blue-700 rounded px-3 py-2 mb-2 cursor-move"
                    >
                      {field.name}
                    </div>
                  ))}
                  {rowFields.length === 0 && (
                    <div className="text-gray-500 dark:text-gray-400 text-center">
                      Drop row fields here
                    </div>
                  )}
                </div>
              </div>

              {/* Column Fields */}
              <div>
                <h4 className="font-medium text-gray-900 dark:text-gray-100 mb-2">Column Fields</h4>
                <div
                  onDragOver={handleDragOver}
                  onDrop={(e) => handleDrop(e, 'column')}
                  className="border-2 border-dashed border-gray-300 dark:border-gray-600 rounded-lg p-4 min-h-[80px] bg-green-50 dark:bg-green-900/20"
                >
                  {columnFields.map((field, index) => (
                    <div
                      key={`${field.name}-${index}`}
                      draggable
                      onDragStart={(e) => handleDragStart(e, { field: field.name, type: 'column', index })}
                      className="bg-green-100 dark:bg-green-800 border border-green-200 dark:border-green-700 rounded px-3 py-2 mb-2 cursor-move"
                    >
                      {field.name}
                    </div>
                  ))}
                  {columnFields.length === 0 && (
                    <div className="text-gray-500 dark:text-gray-400 text-center">
                      Drop column fields here
                    </div>
                  )}
                </div>
              </div>

              {/* Value Fields */}
              <div>
                <h4 className="font-medium text-gray-900 dark:text-gray-100 mb-2">Value Fields</h4>
                <div
                  onDragOver={handleDragOver}
                  onDrop={(e) => handleDrop(e, 'value')}
                  className="border-2 border-dashed border-gray-300 dark:border-gray-600 rounded-lg p-4 min-h-[80px] bg-yellow-50 dark:bg-yellow-900/20"
                >
                  {valueFields.map((field, index) => (
                    <div
                      key={`${field.source_column}-${index}`}
                      className="bg-yellow-100 dark:bg-yellow-800 border border-yellow-200 dark:border-yellow-700 rounded px-3 py-2 mb-2"
                    >
                      <div className="flex items-center justify-between">
                        <span
                          draggable
                          onDragStart={(e) => handleDragStart(e, { field: field.source_column, type: 'value', index })}
                          className="cursor-move"
                        >
                          {field.display_name}
                        </span>
                        <select
                          value={field.aggregation_type}
                          onChange={(e) => updateValueFieldAggregation(index, e.target.value as ValueField['aggregation_type'])}
                          className="ml-2 text-xs bg-white dark:bg-gray-700 border border-gray-300 dark:border-gray-600 rounded px-2 py-1"
                        >
                          <option value="Sum">Sum</option>
                          <option value="Count">Count</option>
                          <option value="Average">Average</option>
                          <option value="Min">Min</option>
                          <option value="Max">Max</option>
                          <option value="StdDev">Std Dev</option>
                        </select>
                      </div>
                    </div>
                  ))}
                  {valueFields.length === 0 && (
                    <div className="text-gray-500 dark:text-gray-400 text-center">
                      Drop value fields here
                    </div>
                  )}
                </div>
              </div>

              {/* Filter Fields */}
              <div>
                <h4 className="font-medium text-gray-900 dark:text-gray-100 mb-2">Filter Fields</h4>
                <div
                  onDragOver={handleDragOver}
                  onDrop={(e) => handleDrop(e, 'filter')}
                  className="border-2 border-dashed border-gray-300 dark:border-gray-600 rounded-lg p-4 min-h-[60px] bg-purple-50 dark:bg-purple-900/20"
                >
                  {filterFields.map((field, index) => (
                    <div
                      key={`${field.name}-${index}`}
                      draggable
                      onDragStart={(e) => handleDragStart(e, { field: field.name, type: 'filter', index })}
                      className="bg-purple-100 dark:bg-purple-800 border border-purple-200 dark:border-purple-700 rounded px-3 py-2 mb-2 cursor-move inline-block mr-2"
                    >
                      {field.name}
                    </div>
                  ))}
                  {filterFields.length === 0 && (
                    <div className="text-gray-500 dark:text-gray-400 text-center">
                      Drop filter fields here
                    </div>
                  )}
                </div>
              </div>
            </div>
          </div>
        )}

        {/* Actions */}
        <div className="flex justify-end gap-3 pt-4 border-t border-gray-200 dark:border-gray-700">
          <Button
            variant="secondary"
            onClick={() => {
              resetForm();
              onClose();
            }}
          >
            Cancel
          </Button>
          <Button
            onClick={createPivotTable}
            disabled={isLoading || !pivotName.trim() || !sourceRange.trim() || valueFields.length === 0}
          >
            {isLoading ? <LoadingSpinner size="sm" /> : 'Create Pivot Table'}
          </Button>
        </div>
      </div>
    </Modal>
  );
};

export default PivotTableBuilder;
