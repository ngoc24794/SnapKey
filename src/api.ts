import { invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import type {
  AppSettings,
  BackupFileInfo,
  CreateSecretInput,
  SecretDetail,
  SecretSummary,
  UpdateSecretInput,
  VaultInfo,
  VaultStatus,
} from './types';

export function vaultStatus(): Promise<VaultStatus> {
  return invoke<VaultStatus>('vault_status');
}

export function initVault(password: string): Promise<VaultStatus> {
  return invoke<VaultStatus>('init_vault', { password });
}

export function unlockVault(password: string): Promise<VaultStatus> {
  return invoke<VaultStatus>('unlock_vault', { password });
}

export function lockVault(): Promise<VaultStatus> {
  return invoke<VaultStatus>('lock_vault');
}

export function listSecrets(): Promise<SecretSummary[]> {
  return invoke<SecretSummary[]>('list_secrets');
}

export function getSecret(id: string): Promise<SecretDetail> {
  return invoke<SecretDetail>('get_secret', { id });
}

export function createSecret(input: CreateSecretInput): Promise<SecretSummary> {
  return invoke<SecretSummary>('create_secret', { input });
}

export function updateSecret(input: UpdateSecretInput): Promise<SecretSummary> {
  return invoke<SecretSummary>('update_secret', { input });
}

export function deleteSecret(id: string): Promise<void> {
  return invoke<void>('delete_secret', { id });
}

export function deleteSecrets(ids: string[]): Promise<number> {
  return invoke<number>('delete_secrets', { ids });
}

export function copySecretToClipboard(id: string, hideAfterMs?: number): Promise<void> {
  return invoke<void>('copy_secret_to_clipboard', { id, hideAfterMs });
}

export function copyTextToClipboard(text: string, hideAfterMs?: number): Promise<void> {
  return invoke<void>('copy_text_to_clipboard', { text, hideAfterMs });
}

export function seedDevSecrets(): Promise<SecretSummary[]> {
  return invoke<SecretSummary[]>('seed_dev_secrets');
}

export function hideWindow(): Promise<void> {
  return invoke<void>('hide_window');
}

export function getSettings(): Promise<AppSettings> {
  return invoke<AppSettings>('get_settings');
}

export function updateSettings(settings: AppSettings): Promise<AppSettings> {
  return invoke<AppSettings>('update_settings', { settings });
}

export function changeMasterPassword(currentPassword: string, newPassword: string): Promise<void> {
  return invoke<void>('change_master_password', { currentPassword, newPassword });
}

export function getVaultInfo(): Promise<VaultInfo> {
  return invoke<VaultInfo>('get_vault_info');
}

export function openVaultFolder(): Promise<void> {
  return invoke<void>('open_vault_folder');
}

export function exportVaultBackup(): Promise<BackupFileInfo | null> {
  return invoke<BackupFileInfo | null>('export_vault_backup');
}

export function pickBackupFile(): Promise<BackupFileInfo | null> {
  return invoke<BackupFileInfo | null>('pick_backup_file');
}

export function restoreVaultBackup(path: string): Promise<void> {
  return invoke<void>('restore_vault_backup', { path });
}

export function setBlurSuppressed(suppressed: boolean): Promise<void> {
  return invoke<void>('set_blur_suppressed', { suppressed });
}

export function onSummon(handler: () => void): Promise<UnlistenFn> {
  return listen('snapkey://summon', () => {
    handler();
  });
}

export function onVaultLocked(handler: () => void): Promise<UnlistenFn> {
  return listen('snapkey://vault-locked', () => {
    handler();
  });
}
