export interface PasswordStrength {
  score: number;
  label: string;
  barClass: string;
  textClass: string;
}

export function evaluatePasswordStrength(val: string): PasswordStrength {
  if (!val) {
    return {
      score: 0,
      label: 'Chưa nhập',
      barClass: 'bg-outline',
      textClass: 'text-on-surface-muted',
    };
  }

  let score = 0;
  if (val.length >= 6) score++;
  if (val.length >= 10) score++;
  if (/[A-Z]/.test(val) && /[0-9]/.test(val)) score++;
  if (/[^A-Za-z0-9]/.test(val)) score++;

  if (score <= 1) {
    return {
      score: Math.max(1, score),
      label: 'Yếu',
      barClass: 'bg-error',
      textClass: 'text-error',
    };
  }
  if (score === 2) {
    return {
      score,
      label: 'Trung bình',
      barClass: 'bg-warning',
      textClass: 'text-warning',
    };
  }
  return {
    score,
    label: 'Mạnh',
    barClass: 'bg-success',
    textClass: 'text-success',
  };
}
