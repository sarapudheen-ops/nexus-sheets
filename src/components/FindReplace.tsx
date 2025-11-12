import { useState, useEffect } from "react";
import { invoke } from "@tauri-apps/api/tauri";

interface FindResult {
  sheet_id: string;
  row: number;
  col: number;
  value: string;
  formula?: string;
}

interface ReplaceResult {
  matches_found: number;
  matches_replaced: number;
}

interface FindReplaceProps {
  isOpen: boolean;
  onClose: () => void;
  mode: "find" | "replace";
  currentSheetId: string;
  onNavigateToCell: (sheetId: string, row: number, col: number) => void;
}

export default function FindReplace({
  isOpen,
  onClose,
  mode,
  currentSheetId,
  onNavigateToCell,
}: FindReplaceProps) {
  const [searchText, setSearchText] = useState("");
  const [replaceText, setReplaceText] = useState("");
  const [searchInValues, setSearchInValues] = useState(true);
  const [searchInFormulas, setSearchInFormulas] = useState(false);
  const [caseSensitive, setCaseSensitive] = useState(false);
  const [wholeWord, setWholeWord] = useState(false);
  const [useRegex, setUseRegex] = useState(false);
  const [searchScope, setSearchScope] = useState<"current" | "all">("current");
  const [results, setResults] = useState<FindResult[]>([]);
  const [currentResultIndex, setCurrentResultIndex] = useState(0);
  const [isSearching, setIsSearching] = useState(false);
  const [message, setMessage] = useState("");

  useEffect(() => {
    if (!isOpen) {
      // Reset state when dialog closes
      setResults([]);
      setCurrentResultIndex(0);
      setMessage("");
    }
  }, [isOpen]);

  const handleFind = async () => {
    if (!searchText) {
      setMessage("Please enter search text");
      return;
    }

    setIsSearching(true);
    setMessage("");

    try {
      let foundResults: FindResult[];

      if (searchScope === "current") {
        foundResults = await invoke<FindResult[]>("find_in_sheet", {
          sheetId: currentSheetId,
          searchText,
          searchInValues,
          searchInFormulas,
          caseSensitive,
          wholeWord,
          useRegex,
        });
      } else {
        foundResults = await invoke<FindResult[]>("find_in_workbook", {
          searchText,
          searchInValues,
          searchInFormulas,
          caseSensitive,
          wholeWord,
          useRegex,
        });
      }

      setResults(foundResults);
      setCurrentResultIndex(0);

      if (foundResults.length === 0) {
        setMessage("No matches found");
      } else {
        setMessage(`Found ${foundResults.length} match${foundResults.length > 1 ? "es" : ""}`);
        // Navigate to first result
        const first = foundResults[0];
        onNavigateToCell(first.sheet_id, first.row, first.col);
      }
    } catch (error) {
      console.error("Find error:", error);
      setMessage(`Error: ${error}`);
    } finally {
      setIsSearching(false);
    }
  };

  const handleFindNext = () => {
    if (results.length === 0) return;

    const nextIndex = (currentResultIndex + 1) % results.length;
    setCurrentResultIndex(nextIndex);

    const result = results[nextIndex];
    onNavigateToCell(result.sheet_id, result.row, result.col);
    setMessage(`Match ${nextIndex + 1} of ${results.length}`);
  };

  const handleFindPrevious = () => {
    if (results.length === 0) return;

    const prevIndex = currentResultIndex === 0 ? results.length - 1 : currentResultIndex - 1;
    setCurrentResultIndex(prevIndex);

    const result = results[prevIndex];
    onNavigateToCell(result.sheet_id, result.row, result.col);
    setMessage(`Match ${prevIndex + 1} of ${results.length}`);
  };

  const handleReplace = async () => {
    if (results.length === 0 || currentResultIndex >= results.length) {
      setMessage("No match selected");
      return;
    }

    const current = results[currentResultIndex];

    try {
      await invoke("replace_in_cell", {
        sheetId: current.sheet_id,
        row: current.row,
        col: current.col,
        newValue: replaceText,
      });

      setMessage("Replaced 1 match");

      // Remove this result from the list
      const newResults = results.filter((_, i) => i !== currentResultIndex);
      setResults(newResults);

      if (newResults.length > 0) {
        // Navigate to next result (or wrap to first)
        const nextIndex = currentResultIndex >= newResults.length ? 0 : currentResultIndex;
        setCurrentResultIndex(nextIndex);
        const next = newResults[nextIndex];
        onNavigateToCell(next.sheet_id, next.row, next.col);
      } else {
        setMessage("No more matches");
      }
    } catch (error) {
      console.error("Replace error:", error);
      setMessage(`Error: ${error}`);
    }
  };

  const handleReplaceAll = async () => {
    if (!searchText) {
      setMessage("Please enter search text");
      return;
    }

    setIsSearching(true);
    setMessage("");

    try {
      const result = await invoke<ReplaceResult>("replace_all", {
        sheetId: searchScope === "current" ? currentSheetId : null,
        searchText,
        replaceText,
        searchInValues,
        searchInFormulas,
        caseSensitive,
        wholeWord,
        useRegex,
      });

      setMessage(
        `Replaced ${result.matches_replaced} of ${result.matches_found} match${result.matches_found > 1 ? "es" : ""}`
      );
      setResults([]);
      setCurrentResultIndex(0);
    } catch (error) {
      console.error("Replace all error:", error);
      setMessage(`Error: ${error}`);
    } finally {
      setIsSearching(false);
    }
  };

  const handleKeyDown = (e: React.KeyboardEvent) => {
    if (e.key === "Enter") {
      if (e.shiftKey) {
        handleFindPrevious();
      } else {
        if (results.length > 0) {
          handleFindNext();
        } else {
          handleFind();
        }
      }
    } else if (e.key === "Escape") {
      onClose();
    }
  };

  if (!isOpen) return null;

  return (
    <div
      className="find-replace-overlay"
      onClick={(e) => {
        if (e.target === e.currentTarget) onClose();
      }}
    >
      <div className="find-replace-dialog" onKeyDown={handleKeyDown}>
        <div className="find-replace-header">
          <h3>{mode === "find" ? "Find" : "Find and Replace"}</h3>
          <button className="close-button" onClick={onClose}>
            ×
          </button>
        </div>

        <div className="find-replace-content">
          <div className="input-group">
            <label>Find:</label>
            <input
              type="text"
              value={searchText}
              onChange={(e) => setSearchText(e.target.value)}
              placeholder="Enter search text"
              autoFocus
            />
          </div>

          {mode === "replace" && (
            <div className="input-group">
              <label>Replace:</label>
              <input
                type="text"
                value={replaceText}
                onChange={(e) => setReplaceText(e.target.value)}
                placeholder="Enter replacement text"
              />
            </div>
          )}

          <div className="options-group">
            <h4>Options</h4>
            <label>
              <input
                type="checkbox"
                checked={searchInValues}
                onChange={(e) => setSearchInValues(e.target.checked)}
              />
              Search in values
            </label>
            <label>
              <input
                type="checkbox"
                checked={searchInFormulas}
                onChange={(e) => setSearchInFormulas(e.target.checked)}
              />
              Search in formulas
            </label>
            <label>
              <input
                type="checkbox"
                checked={caseSensitive}
                onChange={(e) => setCaseSensitive(e.target.checked)}
              />
              Case sensitive
            </label>
            <label>
              <input
                type="checkbox"
                checked={wholeWord}
                onChange={(e) => setWholeWord(e.target.checked)}
              />
              Match whole word
            </label>
            <label>
              <input
                type="checkbox"
                checked={useRegex}
                onChange={(e) => setUseRegex(e.target.checked)}
              />
              Use regular expressions
            </label>
          </div>

          <div className="scope-group">
            <h4>Search Scope</h4>
            <label>
              <input
                type="radio"
                checked={searchScope === "current"}
                onChange={() => setSearchScope("current")}
              />
              Current sheet
            </label>
            <label>
              <input
                type="radio"
                checked={searchScope === "all"}
                onChange={() => setSearchScope("all")}
              />
              All sheets
            </label>
          </div>

          {message && <div className="find-replace-message">{message}</div>}
        </div>

        <div className="find-replace-actions">
          <button onClick={handleFind} disabled={isSearching || !searchText}>
            Find All
          </button>
          <button
            onClick={handleFindNext}
            disabled={results.length === 0}
          >
            Find Next
          </button>
          <button
            onClick={handleFindPrevious}
            disabled={results.length === 0}
          >
            Find Previous
          </button>
          {mode === "replace" && (
            <>
              <button
                onClick={handleReplace}
                disabled={results.length === 0 || !replaceText}
              >
                Replace
              </button>
              <button
                onClick={handleReplaceAll}
                disabled={isSearching || !searchText || !replaceText}
              >
                Replace All
              </button>
            </>
          )}
          <button onClick={onClose}>Close</button>
        </div>
      </div>
    </div>
  );
}
