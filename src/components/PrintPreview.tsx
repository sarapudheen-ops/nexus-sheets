import { useState, useEffect } from "react";
import { invoke } from "@tauri-apps/api/tauri";
import { PageSetup } from "../types";

interface PrintPreviewProps {
  sheetId: string;
  isOpen: boolean;
  onClose: () => void;
}

const PrintPreview = ({ sheetId, isOpen, onClose }: PrintPreviewProps) => {
  const [pageSetup, setPageSetup] = useState<PageSetup | null>(null);
  const [, setOriginalPageSetup] = useState<PageSetup | null>(null);
  const [currentPage, setCurrentPage] = useState(1);
  const [zoomLevel, setZoomLevel] = useState(100); // Percentage

  useEffect(() => {
    if (isOpen && sheetId) {
      loadPageSetup();
    }
  }, [isOpen, sheetId]);

  const loadPageSetup = async () => {
    try {
      const setup = await invoke<PageSetup>("get_page_setup", { sheetId });
      setPageSetup(setup);
      setOriginalPageSetup({...setup}); // Store a copy to revert changes if needed
    } catch (error) {
      console.error("Failed to load page setup:", error);
    }
  };

  const handleApplyChanges = async () => {
    // Apply any changes made in the preview to the actual page setup
    if (pageSetup) {
      try {
        await invoke("print_sheet", { sheetId, pageSetup });
        // Optionally show success message or feedback
      } catch (error) {
        console.error("Failed to apply page setup changes:", error);
      }
    }
  };

  if (!isOpen || !pageSetup) {
    return null;
  }

  return (
    <div className="modal-overlay" onClick={onClose}>
      <div className="modal-content" onClick={(e) => e.stopPropagation()}>
        <div className="modal-header">
          <h2>Print Preview</h2>
          <button className="close-button" onClick={onClose}>×</button>
        </div>
        <div className="modal-body" style={{ display: 'flex', flexDirection: 'column', height: '80vh' }}>
          <div style={{ display: 'flex', gap: '10px', marginBottom: '10px', alignItems: 'center' }}>
            <button 
              onClick={() => setZoomLevel(Math.max(25, zoomLevel - 25))}
              disabled={zoomLevel <= 25}
            >
              Zoom Out
            </button>
            <span>{zoomLevel}%</span>
            <button 
              onClick={() => setZoomLevel(Math.min(200, zoomLevel + 25))} 
              disabled={zoomLevel >= 200}
            >
              Zoom In
            </button>
            
            <div style={{ marginLeft: 'auto', display: 'flex', gap: '10px' }}>
              <button 
                onClick={() => setCurrentPage(Math.max(1, currentPage - 1))} 
                disabled={currentPage <= 1}
              >
                Previous Page
              </button>
              <span>Page {currentPage}</span>
              <button onClick={() => setCurrentPage(currentPage + 1)}>Next Page</button>
            </div>
          </div>
          
          <div style={{ flex: 1, overflow: 'auto', display: 'flex', justifyContent: 'center', alignItems: 'center' }}>
            <div 
              style={{
                width: `${(8.5 * zoomLevel / 100)}in`,
                height: `${(11 * zoomLevel / 100)}in`,
                border: '1px solid #ccc',
                padding: `${(pageSetup.margins.top * zoomLevel / 100)}in ${(pageSetup.margins.right * zoomLevel / 100)}in ${(pageSetup.margins.bottom * zoomLevel / 100)}in ${(pageSetup.margins.left * zoomLevel / 100)}in`,
                backgroundColor: 'white',
                boxShadow: '0 0 10px rgba(0,0,0,0.1)',
                overflow: 'auto',
                position: 'relative',
              }}
            >
              {/* Header */}
              <div 
                style={{ 
                  position: 'absolute', 
                  top: 0, 
                  left: `${pageSetup.margins.left}in`, 
                  right: `${pageSetup.margins.right}in`, 
                  height: '0.5in', 
                  display: 'flex',
                  justifyContent: 'space-between',
                  alignItems: 'center',
                  paddingTop: '0.1in',
                  paddingBottom: '0.1in',
                  fontSize: '10pt'
                }}
              >
                <div style={{ textAlign: 'left' }}>{pageSetup.header.left_section}</div>
                <div style={{ textAlign: 'center' }}>{pageSetup.header.center_section}</div>
                <div style={{ textAlign: 'right' }}>{pageSetup.header.right_section}</div>
              </div>

              {/* Footer */}
              <div 
                style={{ 
                  position: 'absolute', 
                  bottom: 0, 
                  left: `${pageSetup.margins.left}in`, 
                  right: `${pageSetup.margins.right}in`, 
                  height: '0.5in', 
                  display: 'flex',
                  justifyContent: 'space-between',
                  alignItems: 'center',
                  paddingTop: '0.1in',
                  paddingBottom: '0.1in',
                  fontSize: '10pt'
                }}
              >
                <div style={{ textAlign: 'left' }}>{pageSetup.footer.left_section}</div>
                <div style={{ textAlign: 'center' }}>{pageSetup.footer.center_section}</div>
                <div style={{ textAlign: 'right' }}>{pageSetup.footer.right_section}</div>
              </div>

              {/* Content area - simulating printed sheet */}
              <div 
                style={{ 
                  marginTop: '0.6in', 
                  marginBottom: '0.6in',
                  height: 'calc(100% - 1.2in)',
                  border: '1px solid #ddd',
                  backgroundColor: '#fff'
                }}
              >
                {/* Simulated grid content would go here */}
                <div style={{ padding: '10px', fontSize: '12px' }}>
                  <p>Simulated print preview content</p>
                  <p>Actual grid content would be rendered here respecting page breaks and layout</p>
                  <table style={{ borderCollapse: 'collapse', width: '100%' }}>
                    <tbody>
                      {[...Array(5)].map((_, i) => (
                        <tr key={i}>
                          {[...Array(5)].map((_, j) => (
                            <td 
                              key={j} 
                              style={{ 
                                border: '1px solid #ccc', 
                                padding: '4px', 
                                fontSize: '10px',
                                width: `${100/5}%`
                              }}
                            >
                              {`${String.fromCharCode(65+j)}${i+1}`}
                            </td>
                          ))}
                        </tr>
                      ))}
                    </tbody>
                  </table>
                </div>
              </div>
            </div>
          </div>
        </div>
        <div className="modal-footer" style={{ display: 'flex', gap: '10px', justifyContent: 'flex-end' }}>
          <button onClick={onClose}>Close</button>
          <button onClick={handleApplyChanges}>Apply</button>
          <button onClick={async () => {
            // Update the sheet's page setup
            await invoke("print_sheet", { sheetId, pageSetup });
            
            // Get the HTML representation of the sheet for printing
            const printHtml = await invoke<string>("get_print_html", { sheetId });
            
            // Create a new window with the print HTML
            const printWindow = window.open('', '_blank');
            if (printWindow) {
              printWindow.document.write(printHtml);
              printWindow.document.close();
              
              // Wait for the content to load and then print
              printWindow.onload = () => {
                printWindow.print();
                printWindow.close();
              };
            }
          }}>Print</button>
          <button onClick={async () => {
            // Update the sheet's page setup
            await invoke("print_sheet", { sheetId, pageSetup });
            
            // Trigger PDF export in Tauri
            await invoke("export_to_pdf", { sheetId });
          }}>Export to PDF</button>
        </div>
      </div>
    </div>
  );
};

export default PrintPreview;