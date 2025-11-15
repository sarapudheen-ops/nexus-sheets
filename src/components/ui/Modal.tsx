import React, { useEffect, useRef } from 'react';
import { theme } from '../../theme';

export interface ModalProps {
  isOpen: boolean;
  onClose: () => void;
  title?: string;
  size?: 'sm' | 'md' | 'lg' | 'xl' | '2xl' | 'full';
  children: React.ReactNode;
  closeOnOverlayClick?: boolean;
  closeOnEscape?: boolean;
  showCloseButton?: boolean;
  className?: string;
}

const Modal: React.FC<ModalProps> = ({
  isOpen,
  onClose,
  title,
  size = 'md',
  children,
  closeOnOverlayClick = true,
  closeOnEscape = true,
  showCloseButton = true,
  className = ''
}) => {
  const modalRef = useRef<HTMLDivElement>(null);
  const previousActiveElement = useRef<HTMLElement | null>(null);

  useEffect(() => {
    if (isOpen) {
      // Store the currently focused element
      previousActiveElement.current = document.activeElement as HTMLElement;
      
      // Focus the modal
      modalRef.current?.focus();
      
      // Prevent body scroll
      document.body.style.overflow = 'hidden';
    } else {
      // Restore body scroll
      document.body.style.overflow = 'unset';
      
      // Restore focus to the previously focused element
      if (previousActiveElement.current) {
        previousActiveElement.current.focus();
      }
    }

    return () => {
      document.body.style.overflow = 'unset';
    };
  }, [isOpen]);

  useEffect(() => {
    const handleEscape = (event: KeyboardEvent) => {
      if (closeOnEscape && event.key === 'Escape') {
        onClose();
      }
    };

    if (isOpen) {
      document.addEventListener('keydown', handleEscape);
    }

    return () => {
      document.removeEventListener('keydown', handleEscape);
    };
  }, [isOpen, closeOnEscape, onClose]);

  // Focus trap implementation
  useEffect(() => {
    if (!isOpen) return;

    const modal = modalRef.current;
    if (!modal) return;

    const focusableElements = modal.querySelectorAll(
      'button, [href], input, select, textarea, [tabindex]:not([tabindex="-1"])'
    );
    const firstElement = focusableElements[0] as HTMLElement;
    const lastElement = focusableElements[focusableElements.length - 1] as HTMLElement;

    const handleTabKey = (event: KeyboardEvent) => {
      if (event.key !== 'Tab') return;

      if (event.shiftKey) {
        if (document.activeElement === firstElement) {
          event.preventDefault();
          lastElement?.focus();
        }
      } else {
        if (document.activeElement === lastElement) {
          event.preventDefault();
          firstElement?.focus();
        }
      }
    };

    modal.addEventListener('keydown', handleTabKey);

    return () => {
      modal.removeEventListener('keydown', handleTabKey);
    };
  }, [isOpen]);

  if (!isOpen) return null;

  const overlayStyles = {
    position: 'fixed' as const,
    top: 0,
    left: 0,
    right: 0,
    bottom: 0,
    backgroundColor: 'rgba(0, 0, 0, 0.6)',
    display: 'flex',
    alignItems: 'center',
    justifyContent: 'center',
    padding: theme.spacing[4],
    zIndex: theme.zIndex.modal,
    backdropFilter: 'blur(4px)'
  };

  const sizeStyles = {
    sm: { maxWidth: theme.components.modal.maxWidth.sm },
    md: { maxWidth: theme.components.modal.maxWidth.md },
    lg: { maxWidth: theme.components.modal.maxWidth.lg },
    xl: { maxWidth: theme.components.modal.maxWidth.xl },
    '2xl': { maxWidth: theme.components.modal.maxWidth['2xl'] },
    full: { maxWidth: '95vw', maxHeight: '95vh' }
  };

  const modalStyles = {
    backgroundColor: theme.colors.neutral[900],
    borderRadius: theme.borderRadius.lg,
    boxShadow: theme.shadows.xl,
    border: `1px solid ${theme.colors.neutral[700]}`,
    width: '100%',
    maxHeight: '90vh',
    overflow: 'hidden',
    display: 'flex',
    flexDirection: 'column' as const,
    outline: 'none',
    ...sizeStyles[size]
  };

  const headerStyles = {
    padding: theme.spacing[6],
    paddingBottom: title ? theme.spacing[4] : theme.spacing[6],
    borderBottom: title ? `1px solid ${theme.colors.neutral[700]}` : 'none',
    display: 'flex',
    alignItems: 'center',
    justifyContent: 'space-between'
  };

  const titleStyles = {
    fontSize: theme.typography.fontSize.lg,
    fontWeight: theme.typography.fontWeight.semibold,
    color: theme.colors.neutral[100],
    margin: 0
  };

  const closeButtonStyles = {
    background: 'none',
    border: 'none',
    color: theme.colors.neutral[400],
    fontSize: theme.typography.fontSize.xl,
    cursor: 'pointer',
    padding: theme.spacing[2],
    borderRadius: theme.borderRadius.base,
    display: 'flex',
    alignItems: 'center',
    justifyContent: 'center',
    transition: 'all 0.2s ease-in-out',
    width: '2rem',
    height: '2rem'
  };

  const contentStyles = {
    flex: 1,
    overflow: 'auto',
    padding: title ? `0 ${theme.spacing[6]} ${theme.spacing[6]}` : theme.spacing[6]
  };

  const handleOverlayClick = (event: React.MouseEvent) => {
    if (closeOnOverlayClick && event.target === event.currentTarget) {
      onClose();
    }
  };

  const handleCloseButtonHover = (event: React.MouseEvent<HTMLButtonElement>) => {
    event.currentTarget.style.backgroundColor = theme.colors.neutral[800];
    event.currentTarget.style.color = theme.colors.neutral[200];
  };

  const handleCloseButtonLeave = (event: React.MouseEvent<HTMLButtonElement>) => {
    event.currentTarget.style.backgroundColor = 'transparent';
    event.currentTarget.style.color = theme.colors.neutral[400];
  };

  return (
    <div
      style={overlayStyles}
      onClick={handleOverlayClick}
      role="dialog"
      aria-modal="true"
      aria-labelledby={title ? 'modal-title' : undefined}
    >
      <div
        ref={modalRef}
        style={modalStyles}
        className={className}
        tabIndex={-1}
      >
        {(title || showCloseButton) && (
          <div style={headerStyles}>
            {title && (
              <h2 id="modal-title" style={titleStyles}>
                {title}
              </h2>
            )}
            {showCloseButton && (
              <button
                style={closeButtonStyles}
                onClick={onClose}
                onMouseEnter={handleCloseButtonHover}
                onMouseLeave={handleCloseButtonLeave}
                aria-label="Close modal"
              >
                ×
              </button>
            )}
          </div>
        )}
        <div style={contentStyles}>
          {children}
        </div>
      </div>
    </div>
  );
};

export default Modal;
