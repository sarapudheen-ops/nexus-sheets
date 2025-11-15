// Design System and Theme Configuration
export const theme = {
  // Color Palette - WCAG AA compliant
  colors: {
    // Primary colors
    primary: {
      50: '#e6f3ff',
      100: '#b3d9ff',
      200: '#80bfff',
      300: '#4da6ff',
      400: '#1a8cff',
      500: '#0073e6', // Main primary
      600: '#005bb3',
      700: '#004280',
      800: '#002a4d',
      900: '#00111a'
    },
    
    // Neutral colors (dark theme optimized)
    neutral: {
      50: '#f8f9fa',
      100: '#e9ecef',
      200: '#dee2e6',
      300: '#ced4da',
      400: '#adb5bd',
      500: '#6c757d',
      600: '#495057',
      700: '#343a40',
      800: '#212529',
      900: '#1a1d20',
      950: '#0d1117' // Darkest background
    },
    
    // Semantic colors
    success: {
      light: '#4ade80',
      main: '#22c55e',
      dark: '#16a34a',
      bg: '#0f2419'
    },
    warning: {
      light: '#fbbf24',
      main: '#f59e0b',
      dark: '#d97706',
      bg: '#2d1b0f'
    },
    error: {
      light: '#f87171',
      main: '#ef4444',
      dark: '#dc2626',
      bg: '#2d0f0f'
    },
    info: {
      light: '#60a5fa',
      main: '#3b82f6',
      dark: '#2563eb',
      bg: '#0f1629'
    }
  },
  
  // Typography
  typography: {
    fontFamily: {
      sans: ['-apple-system', 'BlinkMacSystemFont', 'Segoe UI', 'Roboto', 'Helvetica Neue', 'Arial', 'sans-serif'],
      mono: ['Consolas', 'Monaco', 'Courier New', 'monospace']
    },
    fontSize: {
      xs: '0.75rem',    // 12px
      sm: '0.875rem',   // 14px
      base: '1rem',     // 16px
      lg: '1.125rem',   // 18px
      xl: '1.25rem',    // 20px
      '2xl': '1.5rem',  // 24px
      '3xl': '1.875rem' // 30px
    },
    fontWeight: {
      normal: '400',
      medium: '500',
      semibold: '600',
      bold: '700'
    },
    lineHeight: {
      tight: '1.25',
      normal: '1.5',
      relaxed: '1.625'
    }
  },
  
  // Spacing
  spacing: {
    0: '0',
    1: '0.25rem',  // 4px
    2: '0.5rem',   // 8px
    3: '0.75rem',  // 12px
    4: '1rem',     // 16px
    5: '1.25rem',  // 20px
    6: '1.5rem',   // 24px
    8: '2rem',     // 32px
    10: '2.5rem',  // 40px
    12: '3rem',    // 48px
    16: '4rem',    // 64px
    20: '5rem',    // 80px
    24: '6rem'     // 96px
  },
  
  // Border radius
  borderRadius: {
    none: '0',
    sm: '0.125rem',   // 2px
    base: '0.25rem',  // 4px
    md: '0.375rem',   // 6px
    lg: '0.5rem',     // 8px
    xl: '0.75rem',    // 12px
    full: '9999px'
  },
  
  // Shadows
  shadows: {
    sm: '0 1px 2px 0 rgba(0, 0, 0, 0.05)',
    base: '0 1px 3px 0 rgba(0, 0, 0, 0.1), 0 1px 2px 0 rgba(0, 0, 0, 0.06)',
    md: '0 4px 6px -1px rgba(0, 0, 0, 0.1), 0 2px 4px -1px rgba(0, 0, 0, 0.06)',
    lg: '0 10px 15px -3px rgba(0, 0, 0, 0.1), 0 4px 6px -2px rgba(0, 0, 0, 0.05)',
    xl: '0 20px 25px -5px rgba(0, 0, 0, 0.1), 0 10px 10px -5px rgba(0, 0, 0, 0.04)',
    inner: 'inset 0 2px 4px 0 rgba(0, 0, 0, 0.06)'
  },
  
  // Z-index layers
  zIndex: {
    dropdown: 1000,
    sticky: 1020,
    fixed: 1030,
    modalBackdrop: 1040,
    modal: 1050,
    popover: 1060,
    tooltip: 1070,
    toast: 1080
  },
  
  // Breakpoints
  breakpoints: {
    sm: '640px',
    md: '768px',
    lg: '1024px',
    xl: '1280px',
    '2xl': '1536px'
  },
  
  // Component specific tokens
  components: {
    button: {
      height: {
        sm: '2rem',    // 32px
        md: '2.5rem',  // 40px
        lg: '3rem'     // 48px
      },
      padding: {
        sm: '0.5rem 0.75rem',
        md: '0.75rem 1rem',
        lg: '1rem 1.5rem'
      }
    },
    input: {
      height: {
        sm: '2rem',
        md: '2.5rem',
        lg: '3rem'
      },
      padding: '0.75rem'
    },
    modal: {
      maxWidth: {
        sm: '28rem',   // 448px
        md: '32rem',   // 512px
        lg: '42rem',   // 672px
        xl: '48rem',   // 768px
        '2xl': '56rem' // 896px
      }
    }
  }
} as const;

// CSS Custom Properties for runtime theme switching
export const cssVariables = `
  :root {
    --color-primary: ${theme.colors.primary[500]};
    --color-primary-hover: ${theme.colors.primary[600]};
    --color-primary-light: ${theme.colors.primary[400]};
    
    --color-bg-primary: ${theme.colors.neutral[950]};
    --color-bg-secondary: ${theme.colors.neutral[900]};
    --color-bg-tertiary: ${theme.colors.neutral[800]};
    
    --color-text-primary: #ffffff;
    --color-text-secondary: ${theme.colors.neutral[300]};
    --color-text-muted: ${theme.colors.neutral[500]};
    
    --color-border: ${theme.colors.neutral[700]};
    --color-border-light: ${theme.colors.neutral[600]};
    
    --color-success: ${theme.colors.success.main};
    --color-warning: ${theme.colors.warning.main};
    --color-error: ${theme.colors.error.main};
    --color-info: ${theme.colors.info.main};
    
    --shadow-sm: ${theme.shadows.sm};
    --shadow-md: ${theme.shadows.md};
    --shadow-lg: ${theme.shadows.lg};
    
    --border-radius: ${theme.borderRadius.base};
    --border-radius-lg: ${theme.borderRadius.lg};
    
    --font-family-sans: ${theme.typography.fontFamily.sans.join(', ')};
    --font-family-mono: ${theme.typography.fontFamily.mono.join(', ')};
  }
`;

// Utility functions
export const getContrastColor = (bgColor: string): string => {
  // Simple contrast calculation - in production, use a proper color library
  const darkColors = [
    theme.colors.neutral[800],
    theme.colors.neutral[900],
    theme.colors.neutral[950],
    theme.colors.primary[600],
    theme.colors.primary[700],
    theme.colors.primary[800]
  ];
  
  return darkColors.includes(bgColor as any) ? '#ffffff' : theme.colors.neutral[900];
};

export const getFocusRing = (color: string = theme.colors.primary[500]) => ({
  outline: `2px solid ${color}`,
  outlineOffset: '2px'
});

// Responsive utilities
export const mediaQuery = {
  sm: `@media (min-width: ${theme.breakpoints.sm})`,
  md: `@media (min-width: ${theme.breakpoints.md})`,
  lg: `@media (min-width: ${theme.breakpoints.lg})`,
  xl: `@media (min-width: ${theme.breakpoints.xl})`,
  '2xl': `@media (min-width: ${theme.breakpoints['2xl']})`
};
