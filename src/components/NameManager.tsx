import { useState, useEffect } from 'react';
import { invoke } from '@tauri-apps/api/tauri';
import { NamedRange, SheetMetadata } from '../types';

interface NameManagerProps {
  isOpen: boolean;
  onClose: () => void;
  sheets: SheetMetadata[];
  currentSheetId: string;
}

export default function NameManager({ isOpen, onClose, sheets, currentSheetId }: NameManagerProps) {
  const [namedRanges, setNamedRanges] = useState<NamedRange[]>([]);
  const [selectedRange, setSelectedRange] = useState<NamedRange | null>(null);
  const [isEditing, setIsEditing] = useState(false);
  const [isCreating, setIsCreating] = useState(false);
  
  // Form state
  const [name, setName] = useState('');
  const [range, setRange] = useState('');
  const [scopeType, setScopeType] = useState<'workbook' | 'sheet'>('workbook');
  const [sheetId, setSheetId] = useState(currentSheetId);
  const [error, setError] = useState('');

  useEffect(() => {
    if (isOpen) {
      loadNamedRanges();
    }
  }, [isOpen]);

  const loadNamedRanges = async () => {
    try {
      const ranges = await invoke<NamedRange[]>('get_named_ranges');
      setNamedRanges(ranges);
    } catch (err) {
      console.error('Failed to load named ranges:', err);
    }
  };

  const handleCreate = () => {
    setIsCreating(true);
    setIsEditing(false);
    setSelectedRange(null);
    setName('');
    setRange('');
    setScopeType('workbook');
    setSheetId(currentSheetId);
    setError('');
  };

  const handleEdit = (namedRange: NamedRange) => {
    setIsEditing(true);
    setIsCreating(false);
    setSelectedRange(namedRange);
    setName(namedRange.name);
    setRange(namedRange.range);
    
    if (typeof namedRange.scope === 'string' && namedRange.scope === 'Workbook') {
      setScopeType('workbook');
      setSheetId(currentSheetId);
    } else if (typeof namedRange.scope === 'object' && 'Sheet' in namedRange.scope) {
      setScopeType('sheet');
      setSheetId(namedRange.scope.Sheet);
    }
    setError('');
  };

  const handleDelete = async (namedRange: NamedRange) => {
    if (!confirm(`Are you sure you want to delete the named range "${namedRange.name}"?`)) {
      return;
    }

    try {
      await invoke('delete_named_range', { name: namedRange.name });
      await loadNamedRanges();
      if (selectedRange?.name === namedRange.name) {
        setSelectedRange(null);
        setIsEditing(false);
        setIsCreating(false);
      }
    } catch (err) {
      setError(err as string);
    }
  };

  const handleSave = async () => {
    setError('');

    // Validate name
    if (!name.trim()) {
      setError('Name cannot be empty');
      return;
    }

    // Validate range
    if (!range.trim()) {
      setError('Range cannot be empty');
      return;
    }

    try {
      // If editing, delete the old one first
      if (isEditing && selectedRange) {
        await invoke('delete_named_range', { name: selectedRange.name });
      }

      // Create the new named range
      await invoke('create_named_range', {
        name: name.trim(),
        range: range.trim(),
        scopeType,
        sheetId: scopeType === 'sheet' ? sheetId : null,
      });

      await loadNamedRanges();
      setIsCreating(false);
      setIsEditing(false);
      setSelectedRange(null);
      setName('');
      setRange('');
      setError('');
    } catch (err) {
      setError(err as string);
    }
  };

  const handleCancel = () => {
    setIsCreating(false);
    setIsEditing(false);
    setSelectedRange(null);
    setName('');
    setRange('');
    setError('');
  };

  const getScopeDisplay = (scope: NamedRange['scope']): string => {
    if (typeof scope === 'string' && scope === 'Workbook') {
      return 'Workbook';
    } else if (typeof scope === 'object' && 'Sheet' in scope) {
      const sheet = sheets.find(s => s.id === scope.Sheet);
      return sheet ? `Sheet: ${sheet.name}` : 'Sheet: Unknown';
    }
    return 'Unknown';
  };

  if (!isOpen) return null;

  return (
    <div className="modal-overlay" onClick={onClose}>
      <div className="modal-content name-manager" onClick={(e) => e.stopPropagation()}>
        <div className="modal-header">
          <h2>Name Manager</h2>
          <button className="close-button" onClick={onClose}>×</button>
        </div>

        <div className="modal-body">
          <div className="name-manager-layout">
            {/* List of named ranges */}
            <div className="named-ranges-list">
              <div className="list-header">
                <h3>Named Ranges</h3>
                <button className="btn-primary" onClick={handleCreate}>
                  New
                </button>
              </div>

              {namedRanges.length === 0 ? (
                <div className="empty-state">No named ranges defined</div>
              ) : (
                <div className="ranges-table">
                  <table>
                    <thead>
                      <tr>
                        <th>Name</th>
                        <th>Range</th>
                        <th>Scope</th>
                        <th>Actions</th>
                      </tr>
                    </thead>
                    <tbody>
                      {namedRanges.map((nr) => (
                        <tr
                          key={nr.name}
                          className={selectedRange?.name === nr.name ? 'selected' : ''}
                          onClick={() => setSelectedRange(nr)}
                        >
                          <td>{nr.name}</td>
                          <td>{nr.range}</td>
                          <td>{getScopeDisplay(nr.scope)}</td>
                          <td>
                            <button
                              className="btn-small"
                              onClick={(e) => {
                                e.stopPropagation();
                                handleEdit(nr);
                              }}
                            >
                              Edit
                            </button>
                            <button
                              className="btn-small btn-danger"
                              onClick={(e) => {
                                e.stopPropagation();
                                handleDelete(nr);
                              }}
                            >
                              Delete
                            </button>
                          </td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                </div>
              )}
            </div>

            {/* Edit/Create form */}
            {(isCreating || isEditing) && (
              <div className="named-range-form">
                <h3>{isEditing ? 'Edit Named Range' : 'Create Named Range'}</h3>

                {error && <div className="error-message">{error}</div>}

                <div className="form-group">
                  <label htmlFor="range-name">Name:</label>
                  <input
                    id="range-name"
                    type="text"
                    value={name}
                    onChange={(e) => setName(e.target.value)}
                    placeholder="e.g., SalesData"
                  />
                  <small>Must start with a letter or underscore</small>
                </div>

                <div className="form-group">
                  <label htmlFor="range-value">Range:</label>
                  <input
                    id="range-value"
                    type="text"
                    value={range}
                    onChange={(e) => setRange(e.target.value)}
                    placeholder="e.g., A1:B10"
                  />
                  <small>Cell reference or range (e.g., A1 or A1:B10)</small>
                </div>

                <div className="form-group">
                  <label htmlFor="range-scope">Scope:</label>
                  <select
                    id="range-scope"
                    value={scopeType}
                    onChange={(e) => setScopeType(e.target.value as 'workbook' | 'sheet')}
                  >
                    <option value="workbook">Workbook</option>
                    <option value="sheet">Sheet</option>
                  </select>
                </div>

                {scopeType === 'sheet' && (
                  <div className="form-group">
                    <label htmlFor="range-sheet">Sheet:</label>
                    <select
                      id="range-sheet"
                      value={sheetId}
                      onChange={(e) => setSheetId(e.target.value)}
                    >
                      {sheets.map((sheet) => (
                        <option key={sheet.id} value={sheet.id}>
                          {sheet.name}
                        </option>
                      ))}
                    </select>
                  </div>
                )}

                <div className="form-actions">
                  <button className="btn-primary" onClick={handleSave}>
                    {isEditing ? 'Update' : 'Create'}
                  </button>
                  <button className="btn-secondary" onClick={handleCancel}>
                    Cancel
                  </button>
                </div>
              </div>
            )}
          </div>
        </div>
      </div>
    </div>
  );
}
