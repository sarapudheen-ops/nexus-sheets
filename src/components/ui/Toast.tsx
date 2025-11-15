import React, { useEffect, useState } from 'react';
import { theme } from '../../theme';

export interface ToastProps {
  id: string;
  type: 'success' | 'error' | 'warning' | 'info';
  title?: string;
  message: string;
  duration?: number;
  onClose: (id: string) => void;
}

export interface ToastContainerProps {
  toasts: ToastProps[];
  position?: 'top-right' | 'top-left' | 'bottom-right' | 'bottom-left' | 'top-center' | 'bottom-center';
}

const Toast: React.FC<ToastProps> = ({
  id,
  type,
  title,
  message,
  duration = 5000,
  onClose
}) => {
  const [isVisible, setIsVisible] = useState(false);
  const [isLeaving, setIsLeaving] = useState(false);

  useEffect(() => {
    // Trigger entrance animation
    const timer = setTimeout(() => setIsVisible(true), 10);
    return () => clearTimeout(timer);
  }, []);

  useEffect(() => {
    if (duration > 0) {
      const timer = setTimeout(() => {
        handleClose();
      }, duration);
      return () => clearTimeout(timer);
    }
  }, [duration]);

  const handleClose = () => {
    setIsLeaving(true);
    setTimeout(() => {
      onClose(id);
    }, 300); // Match animation duration
  };

  const typeStyles = {
    success: {
      backgroundColor: theme.colors.success.bg,
      borderColor: theme.colors.success.main,
      iconColor: theme.colors.success.main
    },
    error: {
      backgroundColor: theme.colors.error.bg,
      borderColor: theme.colors.error.main,
      iconColor: theme.colors.error.main
    },
    warning: {
      backgroundColor: theme.colors.warning.bg,
      borderColor: theme.colors.warning.main,
      iconColor: theme.colors.warning.main
    },
    info: {
      backgroundColor: theme.colors.info.bg,
      borderColor: theme.colors.info.main,
      iconColor: theme.colors.info.main
    }
  };

  const toastStyles = {
    backgroundColor: typeStyles[type].backgroundColor,
    border: `1px solid ${typeStyles[type].borderColor}`,
    borderRadius: theme.borderRadius.lg,
    padding: theme.spacing[4],
    marginBottom: theme.spacing[2],
    maxWidth: '400px',
    boxShadow: theme.shadows.lg,
    display: 'flex',
    alignItems: 'flex-start',
    gap: theme.spacing[3],
    transform: isLeaving 
      ? 'translateX(100%) scale(0.95)' 
      : isVisible 
        ? 'translateX(0) scale(1)' 
        : 'translateX(100%) scale(0.95)',
    opacity: isLeaving ? 0 : isVisible ? 1 : 0,
    transition: 'all 0.3s ease-in-out',
    position: 'relative' as const
  };

  const iconStyles = {
    color: typeStyles[type].iconColor,
    fontSize: '1.25rem',
    flexShrink: 0,
    marginTop: '0.125rem'
  };

  const contentStyles = {
    flex: 1,
    minWidth: 0
  };

  const titleStyles = {
    fontSize: theme.typography.fontSize.sm,
    fontWeight: theme.typography.fontWeight.semibold,
    color: theme.colors.neutral[100],
    margin: 0,
    marginBottom: title ? theme.spacing[1] : 0
  };

  const messageStyles = {
    fontSize: theme.typography.fontSize.sm,
    color: theme.colors.neutral[200],
    margin: 0,
    lineHeight: theme.typography.lineHeight.normal
  };

  const closeButtonStyles = {
    background: 'none',
    border: 'none',
    color: theme.colors.neutral[400],
    cursor: 'pointer',
    padding: theme.spacing[1],
    borderRadius: theme.borderRadius.base,
    fontSize: '1rem',
    lineHeight: 1,
    flexShrink: 0,
    transition: 'color 0.2s ease-in-out'
  };

  const getIcon = () => {
    switch (type) {
      case 'success':
        return '✓';
      case 'error':
        return '✕';
      case 'warning':
        return '⚠';
      case 'info':
        return 'ℹ';
      default:
        return 'ℹ';
    }
  };

  return (
    <div style={toastStyles} role="alert" aria-live="polite">
      <div style={iconStyles} aria-hidden="true">
        {getIcon()}
      </div>
      <div style={contentStyles}>
        {title && <h4 style={titleStyles}>{title}</h4>}
        <p style={messageStyles}>{message}</p>
      </div>
      <button
        style={closeButtonStyles}
        onClick={handleClose}
        aria-label="Close notification"
        onMouseEnter={(e) => {
          e.currentTarget.style.color = theme.colors.neutral[200];
        }}
        onMouseLeave={(e) => {
          e.currentTarget.style.color = theme.colors.neutral[400];
        }}
      >
        ×
      </button>
    </div>
  );
};

export const ToastContainer: React.FC<ToastContainerProps> = ({
  toasts,
  position = 'top-right'
}) => {
  const positionStyles = {
    'top-right': { top: theme.spacing[4], right: theme.spacing[4] },
    'top-left': { top: theme.spacing[4], left: theme.spacing[4] },
    'bottom-right': { bottom: theme.spacing[4], right: theme.spacing[4] },
    'bottom-left': { bottom: theme.spacing[4], left: theme.spacing[4] },
    'top-center': { top: theme.spacing[4], left: '50%', transform: 'translateX(-50%)' },
    'bottom-center': { bottom: theme.spacing[4], left: '50%', transform: 'translateX(-50%)' }
  };

  const containerStyles = {
    position: 'fixed' as const,
    zIndex: theme.zIndex.toast,
    pointerEvents: 'none' as const,
    ...positionStyles[position]
  };

  const flexDirection = position.includes('bottom') ? 'column-reverse' : 'column';
  const listStyles: React.CSSProperties = {
    display: 'flex',
    flexDirection: flexDirection as 'column' | 'column-reverse',
    gap: 0,
    pointerEvents: 'auto'
  };

  if (toasts.length === 0) return null;

  return (
    <div style={containerStyles}>
      <div style={listStyles}>
        {toasts.map((toast) => (
          <Toast key={toast.id} {...toast} />
        ))}
      </div>
    </div>
  );
};

export default Toast;
