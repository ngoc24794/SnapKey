export type SecretType = 'password' | 'connection_string' | 'env' | 'note';

export type ThemeMode = 'dark' | 'light' | 'system';

export interface VaultStatus {
  initialized: boolean;
  unlocked: boolean;
  isDev: boolean;
}

export interface SecretSummary {
  id: string;
  title: string;
  tags: string[];
  secretType: SecretType;
  fieldCount: number;
  updatedAt: string;
}

export interface SecretDetail extends SecretSummary {
  secret: string;
}

export interface CreateSecretInput {
  title: string;
  tags: string[];
  secret: string;
}

export interface UpdateSecretInput {
  id: string;
  title: string;
  tags: string[];
  secret: string;
}

export interface AppSettings {
  globalHotkey: string;
  theme: ThemeMode;
  clipboardClearSecs: number;
  autoLockMins: number;
  startWithWindows: boolean;
  lastBackupAt: string | null;
}

export interface VaultInfo {
  vaultPath: string;
  secretCount: number;
  fileSizeBytes: number;
  lastBackupAt: string | null;
}

export interface BackupFileInfo {
  path: string;
  fileName: string;
  sizeBytes: number;
}
