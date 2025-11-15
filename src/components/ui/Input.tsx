import React, { forwardRef } from 'react';
import { theme } from '../../theme';

export interface InputProps extends Omit<React.InputHTMLAttributes<HTMLInputElement>, 'size'> {
  label?: string;
  error?: string;
  hint?: string;
  leftIcon?: React.ReactNode;
  rightIcon?: React.ReactNode;
  size?: 'sm' | 'md' | 'lg';
  variant?: 'default' | 'filled';
}

const Input = forwardRef<HTMLInputElement, InputProps>(
  ({ 
    label,
    error,
    hint,
    leftIcon,
    rightIcon,
    size = 'md',
    variant = 'default',
    className = '',
    id,
    ...props 
  }, ref) => {
    const inputId = id || `input-${Math.random().toString(36).substr(2, 9)}`;
    
    const containerStyles = {
      display: 'flex',
      flexDirection: 'column' as const,
      gap: theme.spacing[1]
    };

    const labelStyles = {
      fontSize: theme.typography.fontSize.sm,
      fontWeight: theme.typography.fontWeight.medium,
      color: theme.colors.neutral[200],
      marginBottom: theme.spacing[1]
    };

    const inputWrapperStyles = {
      position: 'relative' as const,
      display: 'flex',
      alignItems: 'center'
    };

    const baseInputStyles = {
      width: '100%',
      fontFamily: theme.typography.fontFamily.sans.join(', '),
      fontSize: theme.typography.fontSize.sm,
      lineHeight: theme.typography.lineHeight.normal,
      borderRadius: theme.borderRadius.md,
      border: `1px solid ${error ? theme.colors.error.main : theme.colors.neutral[600]}`,
      backgroundColor: variant === 'filled' ? theme.colors.neutral[800] : theme.colors.neutral[900],
      color: theme.colors.neutral[100],
      transition: 'all 0.2s ease-in-out',
      outline: 'none',
      paddingLeft: leftIcon ? '2.5rem' : theme.components.input.padding,
      paddingRight: rightIcon ? '2.5rem' : theme.components.input.padding,
      paddingTop: theme.components.input.padding,
      paddingBottom: theme.components.input.padding
    };

    const sizeStyles = {
      sm: {
        height: theme.components.input.height.sm,
        fontSize: theme.typography.fontSize.xs,
        padding: '0.5rem'
      },
      md: {
        height: theme.components.input.height.md,
        fontSize: theme.typography.fontSize.sm,
        padding: theme.components.input.padding
      },
      lg: {
        height: theme.components.input.height.lg,
        fontSize: theme.typography.fontSize.base,
        padding: '1rem'
      }
    };

    const iconStyles = {
      position: 'absolute' as const,
      top: '50%',
      transform: 'translateY(-50%)',
      color: theme.colors.neutral[400],
      pointerEvents: 'none' as const,
      zIndex: 1
    };

    const leftIconStyles = {
      ...iconStyles,
      left: theme.spacing[3]
    };

    const rightIconStyles = {
      ...iconStyles,
      right: theme.spacing[3]
    };

    const errorStyles = {
      fontSize: theme.typography.fontSize.xs,
      color: theme.colors.error.main,
      marginTop: theme.spacing[1]
    };

    const hintStyles = {
      fontSize: theme.typography.fontSize.xs,
      color: theme.colors.neutral[400],
      marginTop: theme.spacing[1]
    };

    const combinedInputStyles = {
      ...baseInputStyles,
      ...sizeStyles[size]
    };

    const handleFocus = (e: React.FocusEvent<HTMLInputElement>) => {
      e.currentTarget.style.borderColor = error ? theme.colors.error.main : theme.colors.primary[500];
      e.currentTarget.style.boxShadow = `0 0 0 3px ${error ? theme.colors.error.main : theme.colors.primary[500]}20`;
    };

    const handleBlur = (e: React.FocusEvent<HTMLInputElement>) => {
      e.currentTarget.style.borderColor = error ? theme.colors.error.main : theme.colors.neutral[600];
      e.currentTarget.style.boxShadow = 'none';
    };

    return (
      <div style={containerStyles}>
        {label && (
          <label htmlFor={inputId} style={labelStyles}>
            {label}
          </label>
        )}
        <div style={inputWrapperStyles}>
          {leftIcon && <div style={leftIconStyles}>{leftIcon}</div>}
          <input
            ref={ref}
            id={inputId}
            style={combinedInputStyles}
            className={className}
            onFocus={handleFocus}
            onBlur={handleBlur}
            aria-invalid={error ? 'true' : 'false'}
            aria-describedby={error ? `${inputId}-error` : hint ? `${inputId}-hint` : undefined}
            {...props}
          />
          {rightIcon && <div style={rightIconStyles}>{rightIcon}</div>}
        </div>
        {error && (
          <div id={`${inputId}-error`} style={errorStyles} role="alert">
            {error}
          </div>
        )}
        {hint && !error && (
          <div id={`${inputId}-hint`} style={hintStyles}>
            {hint}
          </div>
        )}
      </div>
    );
  }
);

Input.displayName = 'Input';

export default Input;
