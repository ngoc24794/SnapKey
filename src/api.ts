import { invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import type {
  CreateSecretInput,
  SecretDetail,
  SecretSummary,
  UpdateSecretInput,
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

export function copySecretToClipboard(id: string): Promise<void> {
  return invoke<void>('copy_secret_to_clipboard', { id });
}

export function seedDevSecrets(): Promise<SecretSummary[]> {
  return invoke<SecretSummary[]>('seed_dev_secrets');
}

export function hideWindow(): Promise<void> {
  return invoke<void>('hide_window');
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
