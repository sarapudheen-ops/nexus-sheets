import { useState, useEffect } from "react";
import { invoke } from "@tauri-apps/api/tauri";

interface SheetProtectionProps {
  isOpen: boolean;
  onClose: () => void;
  sheetId: string;
}

interface SheetProtectionInfo {
  password_hash?: string;
  allowed_operations: string[];
}

const SheetProtection: React.FC<SheetProtectionProps> = ({ isOpen, onClose, sheetId }) => {
  const [isProtected, setIsProtected] = useState(false);
  const [password, setPassword] = useState("");
  const [confirmPassword, setConfirmPassword] = useState("");
  const [operations, setOperations] = useState<Record<string, boolean>>({
    select_locked_cells: true,
    select_unlocked_cells: true,
    format_cells: true,
    format_columns: true,
    format_rows: true,
    insert_columns: true,
    insert_rows: true,
    insert_hyperlinks: true,
    delete_columns: true,
    delete_rows: true,
    sort: true,
    filter: true,
    use_auto_filter: true,
    use_pivot_tables: true,
    edit_objects: true,
    edit_scenarios: true,
  });
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState("");

  useEffect(() => {
    if (isOpen && sheetId) {
      loadProtectionStatus();
    }
  }, [isOpen, sheetId]);

  const loadProtectionStatus = async () => {
    try {
      setLoading(true);
      const protectionInfo = await invoke<SheetProtectionInfo | null>("get_sheet_protection_info", {
        sheetId,
      });
      
      if (protectionInfo) {
        setIsProtected(true);
        // Update operations from the stored allowed operations
        const updatedOps: Record<string, boolean> = { ...operations };
        Object.keys(updatedOps).forEach(op => {
          updatedOps[op] = protectionInfo.allowed_operations.includes(op);
        });
        setOperations(updatedOps);
      } else {
        setIsProtected(false);
        // Reset operations to default
        const defaultOps: Record<string, boolean> = {};
        Object.keys(operations).forEach(op => {
          defaultOps[op] = true;
        });
        setOperations(defaultOps);
      }
    } catch (err) {
      console.error("Error loading protection status:", err);
      setError("Failed to load protection status");
    } finally {
      setLoading(false);
    }
  };

  const handleOperationToggle = (operation: string) => {
    setOperations(prev => ({
      ...prev,
      [operation]: !prev[operation]
    }));
  };

  const handleProtectSheet = async () => {
    if (password && password !== confirmPassword) {
      setError("Passwords do not match");
      return;
    }

    try {
      setLoading(true);
      setError("");

      // Get all enabled operations
      const allowedOperations = Object.entries(operations)
        .filter(([_, enabled]) => enabled)
        .map(([op, _]) => op);

      await invoke("protect_sheet", {
        sheetId,
        password: password || null,
        allowedOperations,
      });

      setIsProtected(true);
      
      // Reset password fields
      setPassword("");
      setConfirmPassword("");
      
      onClose();
    } catch (err) {
      console.error("Error protecting sheet:", err);
      setError(`Failed to protect sheet: ${err}`);
    } finally {
      setLoading(false);
    }
  };

  const handleUnprotectSheet = async () => {
    try {
      setLoading(true);
      setError("");
      
      await invoke("unprotect_sheet", {
        sheetId,
        password: password || null,
      });

      setIsProtected(false);
      setPassword("");
      
      onClose();
    } catch (err) {
      console.error("Error unprotecting sheet:", err);
      setError(`Failed to unprotect sheet: ${err}`);
    } finally {
      setLoading(false);
    }
  };

  if (!isOpen) return null;

  return (
    <div className="modal-overlay" onClick={onClose}>
      <div className="modal-content" onClick={(e) => e.stopPropagation()}>
        <div className="modal-header">
          <h2>Sheet Protection</h2>
          <button className="close-button" onClick={onClose}>×</button>
        </div>
        
        <div className="modal-body">
          {error && <div className="error-message">{error}</div>}
          
          <div className="form-group">
            <label>Protection Status: {isProtected ? "Protected" : "Not Protected"}</label>
          </div>
          
          {isProtected && (
            <div className="form-group">
              <label htmlFor="unprotectPassword">Password (required to unprotect):</label>
              <input
                type="password"
                id="unprotectPassword"
                value={password}
                onChange={(e) => setPassword(e.target.value)}
                placeholder="Enter password to unprotect"
              />
            </div>
          )}
          
          {!isProtected && (
            <>
              <div className="form-group">
                <label htmlFor="password">Password (optional):</label>
                <input
                  type="password"
                  id="password"
                  value={password}
                  onChange={(e) => setPassword(e.target.value)}
                  placeholder="Password to protect sheet"
                />
              </div>
              
              <div className="form-group">
                <label htmlFor="confirmPassword">Confirm Password:</label>
                <input
                  type="password"
                  id="confirmPassword"
                  value={confirmPassword}
                  onChange={(e) => setConfirmPassword(e.target.value)}
                  placeholder="Confirm password"
                />
              </div>
            </>
          )}
          
          <div className="form-group">
            <h3>Allowed Operations</h3>
            <div className="checkbox-grid">
              {Object.entries(operations).map(([operation, enabled]) => (
                <div key={operation} className="checkbox-item">
                  <label>
                    <input
                      type="checkbox"
                      checked={enabled}
                      onChange={() => handleOperationToggle(operation)}
                      disabled={isProtected} // Can't change these when already protected
                    />
                    {operation.replace(/_/g, ' ').replace(/\b\w/g, l => l.toUpperCase())}
                  </label>
                </div>
              ))}
            </div>
          </div>
        </div>
        
        <div className="modal-footer">
          {isProtected ? (
            <>
              <button 
                className="btn-danger" 
                onClick={handleUnprotectSheet}
                disabled={loading}
              >
                {loading ? "Unprotecting..." : "Unprotect Sheet"}
              </button>
              <button 
                className="btn-secondary" 
                onClick={onClose}
                disabled={loading}
              >
                Cancel
              </button>
            </>
          ) : (
            <>
              <button 
                className="btn-primary" 
                onClick={handleProtectSheet}
                disabled={loading}
              >
                {loading ? "Protecting..." : "Protect Sheet"}
              </button>
              <button 
                className="btn-secondary" 
                onClick={onClose}
                disabled={loading}
              >
                Cancel
              </button>
            </>
          )}
        </div>
      </div>
    </div>
  );
};

export default SheetProtection;