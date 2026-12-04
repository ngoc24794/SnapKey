export interface SecretField {
  key: string;
  value: string;
  sensitive: boolean;
}

const FORBIDDEN_KEY_CHARS = /[\/\\;@?&{}\[\]"'`$()]/;
const ALLOWED_KEY_CHARS = /^[\p{L}\p{N}_\-. ]+$/u;
const SENSITIVE_KEYWORDS = [
  'pass',
  'pwd',
  'mat khau',
  'secret',
  'token',
  'key',
  'pin',
  'otp',
  'auth',
  'credential',
  'private',
  'cert',
  'cookie',
  'bearer',
];

function normalizeForSensitivity(input: string): string {
  return input
    .normalize('NFD')
    .replace(/[\u0300-\u036f]/g, '')
    .replace(/[đĐ]/g, 'd')
    .toLowerCase();
}

export function isSensitiveFieldKey(key: string): boolean {
  const normalized = normalizeForSensitivity(key);
  return SENSITIVE_KEYWORDS.some((kw) => normalized.includes(kw));
}

function isValidFieldKey(key: string): boolean {
  const trimmed = key.trim();
  if (trimmed.length === 0 || trimmed.length > 40) return false;
  if (trimmed.split(/\s+/).length > 3) return false;
  if (FORBIDDEN_KEY_CHARS.test(trimmed)) return false;
  return ALLOWED_KEY_CHARS.test(trimmed);
}

function parseFieldLine(line: string): SecretField | null {
  const trimmed = line.trim();
  if (!trimmed || trimmed.startsWith('#')) return null;

  const colonSpace = trimmed.indexOf(': ');
  const colonTab = trimmed.indexOf(':\t');
  let colonPos = -1;
  if (colonSpace !== -1 && colonTab !== -1) {
    colonPos = Math.min(colonSpace, colonTab);
  } else if (colonSpace !== -1) {
    colonPos = colonSpace;
  } else if (colonTab !== -1) {
    colonPos = colonTab;
  }

  let eqPos = trimmed.indexOf('=');
  if (eqPos !== -1) {
    const before = trimmed.slice(0, eqPos);
    if (
      before.includes(' ') ||
      before.includes('\t') ||
      before.includes('://') ||
      before.includes(';')
    ) {
      eqPos = -1;
    }
  }

  let sepIdx = -1;
  let sepLen = 0;
  if (colonPos !== -1 && eqPos !== -1) {
    if (colonPos < eqPos) {
      sepIdx = colonPos;
      sepLen = 2;
    } else {
      sepIdx = eqPos;
      sepLen = 1;
    }
  } else if (colonPos !== -1) {
    sepIdx = colonPos;
    sepLen = 2;
  } else if (eqPos !== -1) {
    sepIdx = eqPos;
    sepLen = 1;
  } else {
    return null;
  }

  const key = trimmed.slice(0, sepIdx).trim();
  const value = trimmed.slice(sepIdx + sepLen).trim();
  if (!isValidFieldKey(key) || !value) return null;

  return {
    key,
    value,
    sensitive: isSensitiveFieldKey(key),
  };
}

export function parseSecretFields(content: string): SecretField[] {
  const dataLines = content
    .split(/\r?\n/)
    .map((line) => line.trim())
    .filter((line) => line.length > 0 && !line.startsWith('#'));

  if (dataLines.length < 2) return [];

  const parsed: SecretField[] = [];
  for (const line of dataLines) {
    const field = parseFieldLine(line);
    if (!field) return [];
    parsed.push(field);
  }
  return parsed;
}
