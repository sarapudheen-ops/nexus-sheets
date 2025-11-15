import React, { forwardRef } from 'react';
import { theme } from '../../theme';

export interface ButtonProps extends React.ButtonHTMLAttributes<HTMLButtonElement> {
  variant?: 'primary' | 'secondary' | 'outline' | 'ghost' | 'danger';
  size?: 'sm' | 'md' | 'lg';
  loading?: boolean;
  leftIcon?: React.ReactNode;
  rightIcon?: React.ReactNode;
  fullWidth?: boolean;
}

const Button = forwardRef<HTMLButtonElement, ButtonProps>(
  ({ 
    variant = 'primary', 
    size = 'md', 
    loading = false,
    leftIcon,
    rightIcon,
    fullWidth = false,
    children, 
    className = '',
    disabled,
    ...props 
  }, ref) => {
    const baseStyles = {
      display: 'inline-flex',
      alignItems: 'center',
      justifyContent: 'center',
      gap: theme.spacing[2],
      fontFamily: theme.typography.fontFamily.sans.join(', '),
      fontWeight: theme.typography.fontWeight.medium,
      fontSize: theme.typography.fontSize.sm,
      lineHeight: theme.typography.lineHeight.tight,
      borderRadius: theme.borderRadius.md,
      border: '1px solid transparent',
      cursor: disabled || loading ? 'not-allowed' : 'pointer',
      transition: 'all 0.2s ease-in-out',
      outline: 'none',
      textDecoration: 'none',
      whiteSpace: 'nowrap' as const,
      userSelect: 'none' as const,
      width: fullWidth ? '100%' : 'auto',
      opacity: disabled || loading ? 0.6 : 1,
      position: 'relative' as const
    };

    const sizeStyles = {
      sm: {
        height: theme.components.button.height.sm,
        padding: theme.components.button.padding.sm,
        fontSize: theme.typography.fontSize.xs
      },
      md: {
        height: theme.components.button.height.md,
        padding: theme.components.button.padding.md,
        fontSize: theme.typography.fontSize.sm
      },
      lg: {
        height: theme.components.button.height.lg,
        padding: theme.components.button.padding.lg,
        fontSize: theme.typography.fontSize.base
      }
    };

    const variantStyles = {
      primary: {
        backgroundColor: theme.colors.primary[500],
        color: '#ffffff',
        borderColor: theme.colors.primary[500],
        ':hover': {
          backgroundColor: theme.colors.primary[600],
          borderColor: theme.colors.primary[600]
        },
        ':focus': {
          ...getFocusRing(theme.colors.primary[500])
        },
        ':active': {
          backgroundColor: theme.colors.primary[700],
          borderColor: theme.colors.primary[700]
        }
      },
      secondary: {
        backgroundColor: theme.colors.neutral[700],
        color: theme.colors.neutral[100],
        borderColor: theme.colors.neutral[600],
        ':hover': {
          backgroundColor: theme.colors.neutral[600],
          borderColor: theme.colors.neutral[500]
        },
        ':focus': {
          ...getFocusRing(theme.colors.neutral[500])
        }
      },
      outline: {
        backgroundColor: 'transparent',
        color: theme.colors.primary[400],
        borderColor: theme.colors.primary[500],
        ':hover': {
          backgroundColor: theme.colors.primary[500],
          color: '#ffffff'
        },
        ':focus': {
          ...getFocusRing(theme.colors.primary[500])
        }
      },
      ghost: {
        backgroundColor: 'transparent',
        color: theme.colors.neutral[300],
        borderColor: 'transparent',
        ':hover': {
          backgroundColor: theme.colors.neutral[800],
          color: theme.colors.neutral[100]
        },
        ':focus': {
          ...getFocusRing(theme.colors.neutral[500])
        }
      },
      danger: {
        backgroundColor: theme.colors.error.main,
        color: '#ffffff',
        borderColor: theme.colors.error.main,
        ':hover': {
          backgroundColor: theme.colors.error.dark,
          borderColor: theme.colors.error.dark
        },
        ':focus': {
          ...getFocusRing(theme.colors.error.main)
        }
      }
    };

    const combinedStyles = {
      ...baseStyles,
      ...sizeStyles[size],
      ...variantStyles[variant]
    };

    const handleMouseEnter = (e: React.MouseEvent<HTMLButtonElement>) => {
      if (!disabled && !loading) {
        Object.assign(e.currentTarget.style, variantStyles[variant][':hover']);
      }
    };

    const handleMouseLeave = (e: React.MouseEvent<HTMLButtonElement>) => {
      if (!disabled && !loading) {
        Object.assign(e.currentTarget.style, {
          backgroundColor: variantStyles[variant].backgroundColor,
          borderColor: variantStyles[variant].borderColor,
          color: variantStyles[variant].color
        });
      }
    };

    const handleFocus = (e: React.FocusEvent<HTMLButtonElement>) => {
      if (!disabled && !loading) {
        Object.assign(e.currentTarget.style, variantStyles[variant][':focus']);
      }
    };

    const handleBlur = (e: React.FocusEvent<HTMLButtonElement>) => {
      if (!disabled && !loading) {
        Object.assign(e.currentTarget.style, {
          outline: 'none',
          outlineOffset: 'initial'
        });
      }
    };

    return (
      <button
        ref={ref}
        style={combinedStyles}
        className={className}
        disabled={disabled || loading}
        onMouseEnter={handleMouseEnter}
        onMouseLeave={handleMouseLeave}
        onFocus={handleFocus}
        onBlur={handleBlur}
        aria-disabled={disabled || loading}
        {...props}
      >
        {loading && (
          <div
            style={{
              width: '1rem',
              height: '1rem',
              border: '2px solid transparent',
              borderTop: '2px solid currentColor',
              borderRadius: '50%',
              animation: 'spin 1s linear infinite'
            }}
            aria-hidden="true"
          />
        )}
        {leftIcon && !loading && leftIcon}
        {children}
        {rightIcon && !loading && rightIcon}
      </button>
    );
  }
);

Button.displayName = 'Button';

// Helper function for focus ring (imported from theme)
const getFocusRing = (color: string) => ({
  outline: `2px solid ${color}`,
  outlineOffset: '2px'
});

export default Button;
