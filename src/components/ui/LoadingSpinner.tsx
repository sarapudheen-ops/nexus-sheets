import React from 'react';
import { theme } from '../../theme';

export interface LoadingSpinnerProps {
  size?: 'sm' | 'md' | 'lg' | 'xl';
  color?: string;
  className?: string;
}

const LoadingSpinner: React.FC<LoadingSpinnerProps> = ({
  size = 'md',
  color = theme.colors.primary[500],
  className = ''
}) => {
  const sizeMap = {
    sm: '1rem',
    md: '1.5rem',
    lg: '2rem',
    xl: '3rem'
  };

  const spinnerStyles = {
    width: sizeMap[size],
    height: sizeMap[size],
    border: `2px solid ${theme.colors.neutral[700]}`,
    borderTop: `2px solid ${color}`,
    borderRadius: '50%',
    animation: 'spin 1s linear infinite',
    display: 'inline-block'
  };

  return (
    <div
      style={spinnerStyles}
      className={className}
      role="status"
      aria-label="Loading"
    >
      <span style={{ position: 'absolute', left: '-9999px' }}>Loading...</span>
    </div>
  );
};

export default LoadingSpinner;
