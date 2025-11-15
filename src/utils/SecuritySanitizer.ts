/**
 * Security sanitization system for Nexus Sheets
 * Prevents code injection, XSS, and other security vulnerabilities
 */

export enum SecurityThreatLevel {
  SAFE = 'safe',
  LOW = 'low',
  MEDIUM = 'medium',
  HIGH = 'high',
  CRITICAL = 'critical'
}

export interface SecurityScanResult {
  threatLevel: SecurityThreatLevel;
  threats: string[];
  sanitizedContent: string;
  blocked: boolean;
}

class SecuritySanitizer {
  private dangerousPatterns = [
    // JavaScript execution patterns
    /javascript:/gi,
    /data:text\/html/gi,
    /vbscript:/gi,
    /onload\s*=/gi,
    /onerror\s*=/gi,
    /onclick\s*=/gi,
    /onmouseover\s*=/gi,
    
    // Script tags
    /<script[\s\S]*?>[\s\S]*?<\/script>/gi,
    /<iframe[\s\S]*?>[\s\S]*?<\/iframe>/gi,
    /<object[\s\S]*?>[\s\S]*?<\/object>/gi,
    /<embed[\s\S]*?>[\s\S]*?<\/embed>/gi,
    
    // Formula injection patterns
    /^=.*\+.*cmd/gi,
    /^=.*\+.*powershell/gi,
    /^=.*\+.*bash/gi,
    /^=.*system\(/gi,
    /^=.*exec\(/gi,
    /^=.*eval\(/gi,
    
    // File system access
    /file:\/\//gi,
    /\.\.\/\.\.\//gi,
    /\.\.\\\.\.\\]/gi,
    
    // Network requests
    /fetch\(/gi,
    /XMLHttpRequest/gi,
    /\.ajax\(/gi,
    
    // Dangerous Excel functions
    /CALL\(/gi,
    /REGISTER\(/gi,
    /EXEC\(/gi,
    /SYSTEM\(/gi
  ];

  private suspiciousPatterns = [
    // Potential data exfiltration
    /http[s]?:\/\//gi,
    /ftp:\/\//gi,
    /mailto:/gi,
    
    // Encoding attempts
    /&#x/gi,
    /%[0-9a-f]{2}/gi,
    /\\u[0-9a-f]{4}/gi,
    
    // Suspicious Excel functions
    /INDIRECT\(/gi,
    /OFFSET\(/gi,
    /HYPERLINK\(/gi,
    
    // Large data patterns
    /.{10000,}/g // Very long strings
  ];

  private allowedDomains = [
    'localhost',
    '127.0.0.1',
    // Add your trusted domains here
  ];

  /**
   * Sanitize formula input
   */
  sanitizeFormula(formula: string): SecurityScanResult {
    const threats: string[] = [];
    let sanitizedContent = formula;
    let threatLevel = SecurityThreatLevel.SAFE;
    let blocked = false;

    // Check for dangerous patterns
    for (const pattern of this.dangerousPatterns) {
      if (pattern.test(formula)) {
        threats.push(`Dangerous pattern detected: ${pattern.source}`);
        threatLevel = SecurityThreatLevel.CRITICAL;
        blocked = true;
        sanitizedContent = ''; // Block completely
        break;
      }
    }

    // Check for suspicious patterns if not already blocked
    if (!blocked) {
      for (const pattern of this.suspiciousPatterns) {
        if (pattern.test(formula)) {
          threats.push(`Suspicious pattern detected: ${pattern.source}`);
          threatLevel = Math.max(threatLevel as any, SecurityThreatLevel.MEDIUM as any) as SecurityThreatLevel;
          
          // Remove suspicious content
          sanitizedContent = sanitizedContent.replace(pattern, '[REMOVED]');
        }
      }
    }

    // Additional formula-specific checks
    if (formula.startsWith('=')) {
      const formulaChecks = this.checkFormulaSpecific(formula);
      threats.push(...formulaChecks.threats);
      if (formulaChecks.threatLevel > threatLevel) {
        threatLevel = formulaChecks.threatLevel;
      }
      if (formulaChecks.blocked) {
        blocked = true;
        sanitizedContent = '';
      }
    }

    return {
      threatLevel,
      threats,
      sanitizedContent,
      blocked
    };
  }

  /**
   * Sanitize cell value input
   */
  sanitizeCellValue(value: string): SecurityScanResult {
    const threats: string[] = [];
    let sanitizedContent = value;
    let threatLevel = SecurityThreatLevel.SAFE;
    let blocked = false;

    // Check for HTML/script injection
    if (this.containsHTML(value)) {
      threats.push('HTML content detected in cell value');
      threatLevel = SecurityThreatLevel.HIGH;
      sanitizedContent = this.stripHTML(value);
    }

    // Check for extremely long content (potential DoS)
    if (value.length > 32767) { // Excel cell limit
      threats.push('Content exceeds maximum cell length');
      threatLevel = SecurityThreatLevel.MEDIUM;
      sanitizedContent = value.substring(0, 32767);
    }

    // Check for binary content
    if (this.containsBinaryContent(value)) {
      threats.push('Binary content detected');
      threatLevel = SecurityThreatLevel.HIGH;
      blocked = true;
      sanitizedContent = '';
    }

    return {
      threatLevel,
      threats,
      sanitizedContent,
      blocked
    };
  }

  /**
   * Sanitize file import data
   */
  sanitizeImportData(data: any, fileType: string): SecurityScanResult {
    const threats: string[] = [];
    let sanitizedContent = data;
    let threatLevel = SecurityThreatLevel.SAFE;
    let blocked = false;

    // Check file size
    const dataSize = JSON.stringify(data).length;
    if (dataSize > 100 * 1024 * 1024) { // 100MB limit
      threats.push('File size exceeds security limit');
      threatLevel = SecurityThreatLevel.HIGH;
      blocked = true;
    }

    // Check for suspicious file types
    const dangerousTypes = ['exe', 'bat', 'cmd', 'scr', 'vbs', 'js'];
    if (dangerousTypes.includes(fileType.toLowerCase())) {
      threats.push(`Dangerous file type: ${fileType}`);
      threatLevel = SecurityThreatLevel.CRITICAL;
      blocked = true;
    }

    // Scan content for malicious patterns
    if (typeof data === 'object') {
      const contentScan = this.scanObjectForThreats(data);
      threats.push(...contentScan.threats);
      if (contentScan.threatLevel > threatLevel) {
        threatLevel = contentScan.threatLevel;
      }
    }

    return {
      threatLevel,
      threats,
      sanitizedContent: blocked ? null : sanitizedContent,
      blocked
    };
  }

  /**
   * Sanitize URL for hyperlinks
   */
  sanitizeURL(url: string): SecurityScanResult {
    const threats: string[] = [];
    let sanitizedContent = url;
    let threatLevel = SecurityThreatLevel.SAFE;
    let blocked = false;

    try {
      const urlObj = new URL(url);
      
      // Check protocol
      const allowedProtocols = ['http:', 'https:', 'mailto:'];
      if (!allowedProtocols.includes(urlObj.protocol)) {
        threats.push(`Dangerous protocol: ${urlObj.protocol}`);
        threatLevel = SecurityThreatLevel.HIGH;
        blocked = true;
      }

      // Check domain for external links
      if (urlObj.protocol.startsWith('http')) {
        const isLocalhost = urlObj.hostname === 'localhost' || urlObj.hostname === '127.0.0.1';
        const isTrustedDomain = this.allowedDomains.includes(urlObj.hostname);
        
        if (!isLocalhost && !isTrustedDomain) {
          threats.push(`External domain: ${urlObj.hostname}`);
          threatLevel = SecurityThreatLevel.MEDIUM;
        }
      }

      // Check for suspicious parameters
      if (urlObj.search.includes('javascript:') || urlObj.search.includes('data:')) {
        threats.push('Suspicious URL parameters');
        threatLevel = SecurityThreatLevel.HIGH;
        blocked = true;
      }

    } catch (error) {
      threats.push('Invalid URL format');
      threatLevel = SecurityThreatLevel.MEDIUM;
      blocked = true;
    }

    return {
      threatLevel,
      threats,
      sanitizedContent: blocked ? '' : sanitizedContent,
      blocked
    };
  }

  /**
   * Check formula-specific security issues
   */
  private checkFormulaSpecific(formula: string): {
    threats: string[];
    threatLevel: SecurityThreatLevel;
    blocked: boolean;
  } {
    const threats: string[] = [];
    let threatLevel = SecurityThreatLevel.SAFE;
    let blocked = false;

    // Check for nested function depth (potential stack overflow)
    const nestingDepth = this.calculateNestingDepth(formula);
    if (nestingDepth > 50) {
      threats.push('Excessive function nesting detected');
      threatLevel = SecurityThreatLevel.HIGH;
      blocked = true;
    }

    // Check for circular reference patterns
    if (this.hasCircularReferencePattern(formula)) {
      threats.push('Potential circular reference pattern');
      threatLevel = SecurityThreatLevel.MEDIUM;
    }

    // Check for external data functions
    const externalDataFunctions = ['WEBSERVICE', 'FILTERXML', 'IMPORTDATA'];
    for (const func of externalDataFunctions) {
      if (formula.toUpperCase().includes(func)) {
        threats.push(`External data function detected: ${func}`);
        threatLevel = SecurityThreatLevel.HIGH;
      }
    }

    return { threats, threatLevel, blocked };
  }

  /**
   * Calculate function nesting depth
   */
  private calculateNestingDepth(formula: string): number {
    let depth = 0;
    let maxDepth = 0;
    
    for (const char of formula) {
      if (char === '(') {
        depth++;
        maxDepth = Math.max(maxDepth, depth);
      } else if (char === ')') {
        depth--;
      }
    }
    
    return maxDepth;
  }

  /**
   * Check for circular reference patterns
   */
  private hasCircularReferencePattern(formula: string): boolean {
    // Simple heuristic - look for self-referential patterns
    const cellRefPattern = /[A-Z]+\d+/g;
    const refs = formula.match(cellRefPattern) || [];
    
    // Check if any reference appears multiple times (potential circular)
    const refCounts = new Map<string, number>();
    for (const ref of refs) {
      refCounts.set(ref, (refCounts.get(ref) || 0) + 1);
    }
    
    return Array.from(refCounts.values()).some(count => count > 2);
  }

  /**
   * Check if content contains HTML
   */
  private containsHTML(content: string): boolean {
    const htmlPattern = /<[^>]+>/;
    return htmlPattern.test(content);
  }

  /**
   * Strip HTML from content
   */
  private stripHTML(content: string): string {
    return content.replace(/<[^>]*>/g, '');
  }

  /**
   * Check for binary content
   */
  private containsBinaryContent(content: string): boolean {
    // Check for null bytes and other binary indicators
    return /[\x00-\x08\x0E-\x1F\x7F]/.test(content);
  }

  /**
   * Scan object recursively for threats
   */
  private scanObjectForThreats(obj: any, depth = 0): {
    threats: string[];
    threatLevel: SecurityThreatLevel;
  } {
    const threats: string[] = [];
    let threatLevel = SecurityThreatLevel.SAFE;

    // Prevent deep recursion attacks
    if (depth > 10) {
      threats.push('Object nesting too deep');
      return { threats, threatLevel: SecurityThreatLevel.HIGH };
    }

    if (typeof obj === 'string') {
      const stringScan = this.sanitizeCellValue(obj);
      threats.push(...stringScan.threats);
      if (stringScan.threatLevel > threatLevel) {
        threatLevel = stringScan.threatLevel;
      }
    } else if (typeof obj === 'object' && obj !== null) {
      for (const [key, value] of Object.entries(obj)) {
        // Check key for threats
        if (typeof key === 'string') {
          const keyScan = this.sanitizeCellValue(key);
          threats.push(...keyScan.threats);
        }
        
        // Recursively check value
        const valueScan = this.scanObjectForThreats(value, depth + 1);
        threats.push(...valueScan.threats);
        if (valueScan.threatLevel > threatLevel) {
          threatLevel = valueScan.threatLevel;
        }
      }
    }

    return { threats, threatLevel };
  }

  /**
   * Get security configuration
   */
  getSecurityConfig(): {
    maxCellLength: number;
    maxFileSize: number;
    allowedProtocols: string[];
    allowedDomains: string[];
  } {
    return {
      maxCellLength: 32767,
      maxFileSize: 100 * 1024 * 1024, // 100MB
      allowedProtocols: ['http:', 'https:', 'mailto:'],
      allowedDomains: this.allowedDomains
    };
  }

  /**
   * Update security configuration
   */
  updateSecurityConfig(config: Partial<{
    allowedDomains: string[];
  }>): void {
    if (config.allowedDomains) {
      this.allowedDomains = [...config.allowedDomains];
    }
  }
}

// Global security sanitizer instance
export const securitySanitizer = new SecuritySanitizer();

/**
 * Security utility functions
 */
export const SecurityUtils = {
  /**
   * Quick security check for user input
   */
  quickSecurityCheck(input: string): boolean {
    const result = securitySanitizer.sanitizeCellValue(input);
    return result.threatLevel === SecurityThreatLevel.SAFE;
  },

  /**
   * Sanitize user input with logging
   */
  sanitizeUserInput(input: string, context: string): string {
    const result = securitySanitizer.sanitizeCellValue(input);
    
    if (result.threats.length > 0) {
      console.warn(`Security threats detected in ${context}:`, result.threats);
    }
    
    return result.blocked ? '' : result.sanitizedContent;
  },

  /**
   * Check if formula is safe to execute
   */
  isFormulaSafe(formula: string): boolean {
    const result = securitySanitizer.sanitizeFormula(formula);
    return !result.blocked && result.threatLevel !== SecurityThreatLevel.CRITICAL;
  },

  /**
   * Generate security report
   */
  generateSecurityReport(data: any): {
    overallThreatLevel: SecurityThreatLevel;
    totalThreats: number;
    threatsByCategory: Record<string, number>;
    recommendations: string[];
  } {
    const scan = securitySanitizer.scanObjectForThreats(data);
    
    const recommendations: string[] = [];
    
    if (scan.threatLevel >= SecurityThreatLevel.MEDIUM) {
      recommendations.push('Review and validate all user inputs');
    }
    
    if (scan.threatLevel >= SecurityThreatLevel.HIGH) {
      recommendations.push('Enable additional security monitoring');
      recommendations.push('Consider restricting external data access');
    }
    
    if (scan.threatLevel === SecurityThreatLevel.CRITICAL) {
      recommendations.push('Immediately review and block suspicious content');
      recommendations.push('Audit recent user activities');
    }
    
    return {
      overallThreatLevel: scan.threatLevel,
      totalThreats: scan.threats.length,
      threatsByCategory: {}, // Could be expanded to categorize threats
      recommendations
    };
  }
};
