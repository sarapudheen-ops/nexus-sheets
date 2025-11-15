import React, { useState, useRef, useEffect } from 'react';
import { Editor } from '@monaco-editor/react';
import { Button } from '../ui/Button';
import { Input } from '../ui/Input';
import { Modal } from '../ui/Modal';
import { LoadingSpinner } from '../ui/LoadingSpinner';
import { useToast } from '../../hooks/useToast';
import { invoke } from '@tauri-apps/api/core';

interface Script {
  id: string;
  name: string;
  description: string;
  code: string;
  language: 'JavaScript' | 'TypeScript';
  triggers: ScriptTrigger[];
  enabled: boolean;
  version: number;
  author?: string;
  created_at: string;
  modified_at: string;
}

interface ScriptTrigger {
  type: 'OnOpen' | 'OnClose' | 'OnCellChange' | 'Manual';
  sheet_id?: string;
  range?: string;
}

interface ScriptEditorProps {
  isOpen: bool an;
  onClose: () => void;
  script?: Script;
  onSave: (script: Script) => void;
}

export const ScriptEditor: React.FC<ScriptEditorProps> = ({
  isOpen,
  onClose,
  script,
  onSave,
}) => {
  const [name, setName] = useState(script?.name || '');
  const [description, setDescription] = useState(script?.description || '');
  const [code, setCode] = useState(script?.code || getDefaultCode());
  const [language, setLanguage] = useState<'JavaScript' | 'TypeScript'>(script?.language || 'JavaScript');
  const [triggers, setTriggers] = useState<ScriptTrigger[]>(script?.triggers || [{ type: 'Manual' }]);
  const [enabled, setEnabled] = useState(script?.enabled !== false);
  const [isExecuting, setIsExecuting] = useState(false);
  const [isValidating, setIsValidating] = useState(false);
  const [validationErrors, setValidationErrors] = useState<string[]>([]);
  
  const editorRef = useRef<any>(null);
  const { showToast } = useToast();

  useEffect(() => {
    if (script) {
      setName(script.name);
      setDescription(script.description);
      setCode(script.code);
      setLanguage(script.language);
      setTriggers(script.triggers);
      setEnabled(script.enabled);
    }
  }, [script]);

  const handleEditorDidMount = (editor: any, monaco: any) => {
    editorRef.current = editor;
    
    // Configure Monaco Editor for Nexus Sheets API
    monaco.languages.typescript.javascriptDefaults.setExtraLibs([{
      content: getNexusAPIDefinitions(),
      filePath: 'file:///nexus-sheets.d.ts'
    }]);

    // Add custom theme
    monaco.editor.defineTheme('nexus-dark', {
      base: 'vs-dark',
      inherit: true,
      rules: [
        { token: 'comment', foreground: '6A9955' },
        { token: 'keyword', foreground: '569CD6' },
        { token: 'string', foreground: 'CE9178' },
        { token: 'number', foreground: 'B5CEA8' },
      ],
      colors: {
        'editor.background': '#1e1e1e',
        'editor.foreground': '#d4d4d4',
      }
    });
    
    monaco.editor.setTheme('nexus-dark');
  };

  const validateCode = async () => {
    if (!code.trim()) {
      setValidationErrors(['Code cannot be empty']);
      return false;
    }

    setIsValidating(true);
    setValidationErrors([]);

    try {
      const result = await invoke<{ success: bool ean; errors: string[] }>('validate_script_code', {
        code,
        language,
      });

      if (!result.success) {
        setValidationErrors(result.errors);
        return false;
      }

      return true;
    } catch (error) {
      setValidationErrors([`Validation error: ${error}`]);
      return false;
    } finally {
      setIsValidating(false);
    }
  };

  const executeScript = async () => {
    const isValid = await validateCode();
    if (!isValid) {
      showToast('Please fix validation errors before executing', 'error');
      return;
    }

    setIsExecuting(true);

    try {
      const result = await invoke<{
        success: boolean;
        value?: string;
        error?: string;
        execution_time_ms: number;
      }>('execute_script_code', {
        code,
        language,
      });

      if (result.success) {
        showToast(`Script executed successfully in ${result.execution_time_ms}ms`, 'success');
        if (result.value) {
          console.log('Script result:', result.value);
        }
      } else {
        showToast(`Script error: ${result.error}`, 'error');
      }
    } catch (error) {
      showToast(`Execution error: ${error}`, 'error');
    } finally {
      setIsExecuting(false);
    }
  };

  const handleSave = async () => {
    if (!name.trim()) {
      showToast('Script name is required', 'error');
      return;
    }

    const isValid = await validateCode();
    if (!isValid) {
      showToast('Please fix validation errors before saving', 'error');
      return;
    }

    const updatedScript: Script = {
      id: script?.id || '',
      name: name.trim(),
      description: description.trim(),
      code,
      language,
      triggers,
      enabled,
      version: (script?.version || 0) + 1,
      author: script?.author,
      created_at: script?.created_at || new Date().toISOString(),
      modified_at: new Date().toISOString(),
    };

    onSave(updatedScript);
  };

  const addTrigger = () => {
    setTriggers([...triggers, { type: 'Manual' }]);
  };

  const removeTrigger = (index: number) => {
    setTriggers(triggers.filter((_, i) => i !== index));
  };

  const updateTrigger = (index: number, trigger: ScriptTrigger) => {
    const newTriggers = [...triggers];
    newTriggers[index] = trigger;
    setTriggers(newTriggers);
  };

  const insertCodeSnippet = (snippet: string) => {
    if (editorRef.current) {
      const editor = editorRef.current;
      const position = editor.getPosition();
      editor.executeEdits('', [{
        range: {
          startLineNumber: position.lineNumber,
          startColumn: position.column,
          endLineNumber: position.lineNumber,
          endColumn: position.column,
        },
        text: snippet,
      }]);
      editor.focus();
    }
  };

  if (!isOpen) return null;

  return (
    <Modal size="full" onClose={onClose}>
      <div className="flex flex-col h-full">
        {/* Header */}
        <div className="flex items-center justify-between p-4 border-b border-gray-200 dark:border-gray-700">
          <div className="flex items-center space-x-4">
            <h2 className="text-xl font-semibold">
              {script ? 'Edit Script' : 'New Script'}
            </h2>
            <div className="flex items-center space-x-2">
              <span className="text-sm text-gray-500">Language:</span>
              <select
                value={language}
                onChange={(e) => setLanguage(e.target.value as 'JavaScript' | 'TypeScript')}
                className="px-2 py-1 text-sm border border-gray-300 rounded dark:border-gray-600 dark:bg-gray-700"
              >
                <option value="JavaScript">JavaScript</option>
                <option value="TypeScript">TypeScript</option>
              </select>
            </div>
          </div>
          <div className="flex items-center space-x-2">
            <Button
              variant="outline"
              size="sm"
              onClick={validateCode}
              disabled={isValidating}
            >
              {isValidating ? <LoadingSpinner size="sm" /> : 'Validate'}
            </Button>
            <Button
              variant="secondary"
              size="sm"
              onClick={executeScript}
              disabled={isExecuting || validationErrors.length > 0}
            >
              {isExecuting ? <LoadingSpinner size="sm" /> : 'Test Run'}
            </Button>
            <Button onClick={handleSave}>Save</Button>
            <Button variant="outline" onClick={onClose}>Cancel</Button>
          </div>
        </div>

        {/* Content */}
        <div className="flex flex-1 overflow-hidden">
          {/* Left Sidebar */}
          <div className="w-80 border-r border-gray-200 dark:border-gray-700 p-4 overflow-y-auto">
            <div className="space-y-4">
              {/* Basic Info */}
              <div>
                <label className="block text-sm font-medium mb-1">Name *</label>
                <Input
                  value={name}
                  onChange={(e) => setName(e.target.value)}
                  placeholder="Script name"
                />
              </div>

              <div>
                <label className="block text-sm font-medium mb-1">Description</label>
                <textarea
                  value={description}
                  onChange={(e) => setDescription(e.target.value)}
                  placeholder="What does this script do?"
                  className="w-full px-3 py-2 text-sm border border-gray-300 rounded-md resize-none dark:border-gray-600 dark:bg-gray-700"
                  rows={3}
                />
              </div>

              {/* Triggers */}
              <div>
                <div className="flex items-center justify-between mb-2">
                  <label className="block text-sm font-medium">Triggers</label>
                  <Button size="sm" variant="outline" onClick={addTrigger}>
                    Add
                  </Button>
                </div>
                <div className="space-y-2">
                  {triggers.map((trigger, index) => (
                    <TriggerEditor
                      key={index}
                      trigger={trigger}
                      onChange={(newTrigger) => updateTrigger(index, newTrigger)}
                      onRemove={() => removeTrigger(index)}
                    />
                  ))}
                </div>
              </div>

              {/* Settings */}
              <div>
                <label className="flex items-center">
                  <input
                    type="checkbox"
                    checked={enabled}
                    onChange={(e) => setEnabled(e.target.checked)}
                    className="mr-2"
                  />
                  <span className="text-sm font-medium">Enabled</span>
                </label>
              </div>

              {/* Code Snippets */}
              <div>
                <label className="block text-sm font-medium mb-2">Code Snippets</label>
                <div className="space-y-1">
                  {getCodeSnippets().map((snippet) => (
                    <button
                      key={snippet.name}
                      onClick={() => insertCodeSnippet(snippet.code)}
                      className="w-full text-left px-2 py-1 text-xs hover:bg-gray-100 dark:hover:bg-gray-700 rounded"
                    >
                      {snippet.name}
                    </button>
                  ))}
                </div>
              </div>
            </div>
          </div>

          {/* Editor */}
          <div className="flex-1 flex flex-col">
            {/* Validation Errors */}
            {validationErrors.length > 0 && (
              <div className="bg-red-50 border border-red-200 p-2">
                <h4 className="text-sm font-medium text-red-800 mb-1">Validation Errors:</h4>
                <ul className="text-sm text-red-700">
                  {validationErrors.map((error, index) => (
                    <li key={index}>• {error}</li>
                  ))}
                </ul>
              </div>
            )}

            {/* Monaco Editor */}
            <div className="flex-1">
              <Editor
                height="100%"
                language={language.toLowerCase()}
                value={code}
                onChange={(value) => setCode(value || '')}
                onMount={handleEditorDidMount}
                options={{
                  minimap: { enabled: true },
                  fontSize: 14,
                  lineNumbers: 'on',
                  wordWrap: 'on',
                  automaticLayout: true,
                  suggestOnTriggerCharacters: true,
                  quickSuggestions: true,
                  formatOnPaste: true,
                  formatOnType: true,
                }}
              />
            </div>
          </div>
        </div>
      </div>
    </Modal>
  );
};

// Trigger Editor Component
interface TriggerEditorProps {
  trigger: ScriptTrigger;
  onChange: (trigger: ScriptTrigger) => void;
  onRemove: () => void;
}

const TriggerEditor: React.FC<TriggerEditorProps> = ({ trigger, onChange, onRemove }) => {
  return (
    <div className="flex items-center space-x-2 p-2 border border-gray-200 rounded dark:border-gray-600">
      <select
        value={trigger.type}
        onChange={(e) => onChange({ ...trigger, type: e.target.value as any })}
        className="flex-1 text-xs px-2 py-1 border border-gray-300 rounded dark:border-gray-600 dark:bg-gray-700"
      >
        <option value="Manual">Manual</option>
        <option value="OnOpen">On Open</option>
        <option value="OnClose">On Close</option>
        <option value="OnCellChange">On Cell Change</option>
      </select>
      <button
        onClick={onRemove}
        className="text-red-500 hover:text-red-700 text-xs"
      >
        ✕
      </button>
    </div>
  );
};

// Helper Functions
function getDefaultCode(): string {
  return `// Nexus Sheets Script
// Available API: nexus.getCellValue, nexus.setCellValue, nexus.getRange, etc.

nexus.log("Script started!");

// Example: Set a welcome message
nexus.setCellValue(nexus.getActiveSheet(), 0, 0, "Hello from Script!");

// Example: Get and process data
const value = nexus.getCellValue(nexus.getActiveSheet(), 0, 0);
nexus.log("Cell A1 value: " + value);

// Example: Work with ranges
const data = nexus.getRange(nexus.getActiveSheet(), "A1:C3");
nexus.log("Range data: " + JSON.stringify(data));

nexus.log("Script completed!");
`;
}

function getNexusAPIDefinitions(): string {
  return `
declare namespace nexus {
  function getCellValue(sheet: string, row: number, col: number): string;
  function setCellValue(sheet: string, row: number, col: number, value: string): void;
  function getCellFormula(sheet: string, row: number, col: number): string;
  function setCellFormat(sheet: string, row: number, col: number, format: any): void;
  
  function getRange(sheet: string, range: string): string[][];
  function setRange(sheet: string, range: string, data: string[][]): void;
  function copyRange(fromSheet: string, fromRange: string, toSheet: string, toRow: number, toCol: number): void;
  
  function getActiveSheet(): string;
  function setActiveSheet(sheetId: string): void;
  function createSheet(name: string): string;
  function deleteSheet(sheetId: string): void;
  function getSheets(): string[];
  
  function registerFunction(name: string, func: (...args: any[]) => any): void;
  
  function showDialog(title: string, message: string, buttons: string[]): string;
  function showInputDialog(title: string, prompt: string, defaultValue?: string): string;
  
  function on(event: string, handler: (event: any) => void): void;
  function log(message: string): void;
  function sleep(ms: number): void;
}
`;
}

function getCodeSnippets() {
  return [
    {
      name: 'Get Cell Value',
      code: 'const value = nexus.getCellValue(nexus.getActiveSheet(), 0, 0);'
    },
    {
      name: 'Set Cell Value',
      code: 'nexus.setCellValue(nexus.getActiveSheet(), 0, 0, "New Value");'
    },
    {
      name: 'Get Range Data',
      code: 'const data = nexus.getRange(nexus.getActiveSheet(), "A1:C10");'
    },
    {
      name: 'Process Range',
      code: `const data = nexus.getRange(nexus.getActiveSheet(), "A1:A10");
for (let i = 0; i < data.length; i++) {
  const value = parseFloat(data[i][0]) || 0;
  // Process value
}`
    },
    {
      name: 'Show Dialog',
      code: 'const result = nexus.showDialog("Title", "Message", ["OK", "Cancel"]);'
    },
    {
      name: 'Register Custom Function',
      code: `nexus.registerFunction("DOUBLE", function(value) {
  return parseFloat(value) * 2;
});`
    },
    {
      name: 'Event Handler',
      code: `nexus.on("cellChange", function(event) {
  nexus.log("Cell changed: " + event.cellAddress);
});`
    },
  ];
}

export default ScriptEditor;
