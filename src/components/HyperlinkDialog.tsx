import { invoke } from "@tauri-apps/api/tauri";
import React, { useState, useEffect } from "react";

interface HyperlinkDialogProps {
  isOpen: boolean;
  onClose: () => void;
  sheetId: string;
  row: number;
  col: number;
}

const HyperlinkDialog: React.FC<HyperlinkDialogProps> = ({
  isOpen,
  onClose,
  sheetId,
  row,
  col
}) => {
  const [url, setUrl] = useState("");
  const [displayText, setDisplayText] = useState("");
  const [tooltip, setTooltip] = useState("");
  const [linkType, setLinkType] = useState<'url' | 'email' | 'cell' | 'sheet'>('url');
  const [loading, setLoading] = useState(false);

  // Load existing hyperlink if it exists
  useEffect(() => {
    if (isOpen) {
      loadExistingHyperlink();
    }
  }, [isOpen, sheetId, row, col]);

  const loadExistingHyperlink = async () => {
    try {
      setLoading(true);
      const hyperlink = await invoke<any>("get_hyperlink", {
        sheetId,
        row,
        col
      });

      if (hyperlink) {
        // Extract URL based on link type
        if (hyperlink.link_type.Url) {
          setUrl(hyperlink.link_type.Url);
          setLinkType('url');
        } else if (hyperlink.link_type.Email) {
          setUrl(hyperlink.link_type.Email);
          setLinkType('email');
        } else if (hyperlink.link_type.CellReference) {
          setUrl(hyperlink.link_type.CellReference);
          setLinkType('cell');
        } else if (hyperlink.link_type.SheetReference) {
          setUrl(hyperlink.link_type.SheetReference);
          setLinkType('sheet');
        }
        
        setDisplayText(hyperlink.display_text || "");
        setTooltip(hyperlink.tooltip || "");
      } else {
        // Reset form for new hyperlink
        setUrl("");
        setDisplayText("");
        setTooltip("");
        setLinkType('url');
      }
    } catch (error) {
      console.error("Failed to load existing hyperlink:", error);
      // Reset form for new hyperlink
      setUrl("");
      setDisplayText("");
      setTooltip("");
      setLinkType('url');
    } finally {
      setLoading(false);
    }
  };

  const handleSave = async () => {
    try {
      setLoading(true);
      
      // Save or update the hyperlink
      await invoke("add_hyperlink", {
        sheetId,
        row,
        col,
        url,  // The target URL/destination
        display_text: displayText || undefined,
        tooltip: tooltip || undefined
      });
      
      onClose();
    } catch (error) {
      console.error("Failed to save hyperlink:", error);
      alert(`Failed to save hyperlink: ${error}`);
    } finally {
      setLoading(false);
    }
  };

  const handleRemove = async () => {
    if (window.confirm("Are you sure you want to remove this hyperlink?")) {
      try {
        setLoading(true);
        await invoke("remove_hyperlink", {
          sheetId,
          row,
          col
        });
        onClose();
      } catch (error) {
        console.error("Failed to remove hyperlink:", error);
        alert(`Failed to remove hyperlink: ${error}`);
      } finally {
        setLoading(false);
      }
    }
  };

  if (!isOpen) return null;

  return (
    <div className="modal-overlay" onClick={onClose}>
      <div className="modal-content" onClick={(e) => e.stopPropagation()}>
        <div className="modal-header">
          <h2>Hyperlink</h2>
          <button className="close-button" onClick={onClose}>×</button>
        </div>
        
        <div className="modal-body">
          {loading && <div className="loading">Loading...</div>}
          
          <div className="form-group">
            <label>Link Type:</label>
            <select 
              value={linkType} 
              onChange={(e) => setLinkType(e.target.value as any)}
              className="form-control"
              disabled={loading}
            >
              <option value="url">Web Page</option>
              <option value="email">Email Address</option>
              <option value="cell">Cell Reference</option>
              <option value="sheet">Sheet Reference</option>
            </select>
          </div>
          
          <div className="form-group">
            <label>{linkType === 'email' ? 'Email Address:' : linkType === 'cell' ? 'Cell Reference:' : linkType === 'sheet' ? 'Sheet Name:' : 'Web Address:'}</label>
            <input
              type="text"
              value={url}
              onChange={(e) => setUrl(e.target.value)}
              placeholder={
                linkType === 'email' ? 'example@domain.com' :
                linkType === 'cell' ? 'Sheet2!A1' :
                linkType === 'sheet' ? 'Sheet2' :
                'https://www.example.com'
              }
              className="form-control"
              disabled={loading}
            />
          </div>
          
          <div className="form-group">
            <label>Display Text (optional):</label>
            <input
              type="text"
              value={displayText}
              onChange={(e) => setDisplayText(e.target.value)}
              placeholder="Leave blank to use cell value"
              className="form-control"
              disabled={loading}
            />
          </div>
          
          <div className="form-group">
            <label>Tooltip (optional):</label>
            <input
              type="text"
              value={tooltip}
              onChange={(e) => setTooltip(e.target.value)}
              placeholder="Information to show on hover"
              className="form-control"
              disabled={loading}
            />
          </div>
        </div>
        
        <div className="modal-footer">
          <button 
            className="btn-danger" 
            onClick={handleRemove}
            disabled={loading}
          >
            Remove
          </button>
          <button 
            className="btn-secondary" 
            onClick={onClose}
            disabled={loading}
          >
            Cancel
          </button>
          <button 
            className="btn-primary" 
            onClick={handleSave}
            disabled={loading}
          >
            {loading ? "Saving..." : "Save"}
          </button>
        </div>
      </div>
    </div>
  );
};

export default HyperlinkDialog;