<script setup lang="ts">
import { nextTick, onMounted, onUnmounted, ref } from 'vue';
import type { UnlistenFn } from '@tauri-apps/api/event';
import {
  changeMasterPassword,
  copySecretToClipboard,
  copyTextToClipboard,
  createSecret,
  deleteSecret,
  deleteSecrets,
  getSecret,
  getSettings,
  hideWindow,
  initVault,
  listSecrets,
  lockVault,
  onSummon,
  onVaultLocked,
  seedDevSecrets,
  unlockVault,
  updateSecret,
  updateSettings,
  vaultStatus,
} from './api';
import BackupRestoreView from './components/BackupRestoreView.vue';
import ChangePasswordView from './components/ChangePasswordView.vue';
import CommandPaletteView from './components/CommandPaletteView.vue';
import FieldPickerView from './components/FieldPickerView.vue';
import QuickEditView from './components/QuickEditView.vue';
import SettingsView from './components/SettingsView.vue';
import VaultUnlockView from './components/VaultUnlockView.vue';
import { useTheme } from './composables/useTheme';
import type { SecretField } from './utils/secretFields';
import type {
  AppSettings,
  CreateSecretInput,
  SecretDetail,
  SecretSummary,
  UpdateSecretInput,
  VaultStatus,
} from './types';

type ViewMode = 'unlock' | 'search' | 'fields' | 'form' | 'settings' | 'change-password' | 'backup';

interface FieldAutoAdvanceSession {
  secretId: string;
  nextIndex: number;
  expiresAt: number;
}

const { applyTheme } = useTheme();

const view = ref<ViewMode>('unlock');
const status = ref<VaultStatus>({
  initialized: true,
  unlocked: false,
  isDev: false,
});
const settings = ref<AppSettings>({
  globalHotkey: 'Alt+Space',
  theme: 'dark',
  clipboardClearSecs: 20,
  autoLockMins: 15,
  startWithWindows: false,
  lastBackupAt: null,
});
const secrets = ref<SecretSummary[]>([]);
const formMode = ref<'create' | 'edit'>('create');
const editingSecret = ref<SecretDetail | null>(null);
const activeFieldSecret = ref<SecretDetail | null>(null);
const activeFieldInitialIndex = ref(0);
let fieldSession: FieldAutoAdvanceSession | null = null;

const loading = ref(false);
const saving = ref(false);
const seeding = ref(false);
const error = ref<string | null>(null);
const toast = ref<string | null>(null);

const unlockViewRef = ref<InstanceType<typeof VaultUnlockView> | null>(null);
const paletteViewRef = ref<InstanceType<typeof CommandPaletteView> | null>(null);
const formViewRef = ref<InstanceType<typeof QuickEditView> | null>(null);
const changePasswordRef = ref<InstanceType<typeof ChangePasswordView> | null>(null);

let unlistenSummon: UnlistenFn | null = null;
let unlistenLocked: UnlistenFn | null = null;
let toastTimer: ReturnType<typeof setTimeout> | null = null;

function formatError(err: unknown): string {
  if (typeof err === 'string') return err;
  if (err instanceof Error) return err.message;
  return 'Đã xảy ra lỗi không mong muốn.';
}

function showToast(message: string, durationMs = 2400): void {
  toast.value = message;
  if (toastTimer) {
    clearTimeout(toastTimer);
  }
  toastTimer = setTimeout(() => {
    toast.value = null;
  }, durationMs);
}

function focusCurrentView(): void {
  nextTick(() => {
    if (view.value === 'unlock') {
      unlockViewRef.value?.focusInput();
    } else if (view.value === 'search') {
      paletteViewRef.value?.focusInput();
    } else if (view.value === 'form') {
      formViewRef.value?.focusInput();
    } else if (view.value === 'change-password') {
      changePasswordRef.value?.focusInput();
    }
  });
}

async function loadSecrets(): Promise<void> {
  secrets.value = await listSecrets();
}

async function loadSettings(): Promise<void> {
  try {
    const loaded = await getSettings();
    settings.value = loaded;
    applyTheme(loaded.theme);
  } catch {
  }
}

async function refreshVaultState(): Promise<void> {
  try {
    const nextStatus = await vaultStatus();
    status.value = nextStatus;
    if (nextStatus.unlocked) {
      await loadSecrets();
      view.value = 'search';
    } else {
      secrets.value = [];
      view.value = 'unlock';
    }
    focusCurrentView();
  } catch (err) {
    error.value = formatError(err);
  }
}

async function handleUnlockSubmit(password: string): Promise<void> {
  loading.value = true;
  error.value = null;
  try {
    const nextStatus = status.value.initialized
      ? await unlockVault(password)
      : await initVault(password);
    status.value = nextStatus;
    await loadSecrets();
    view.value = 'search';
    focusCurrentView();
  } catch (err) {
    error.value = formatError(err);
    unlockViewRef.value?.focusInput();
  } finally {
    loading.value = false;
  }
}

async function handleOpenFields(id: string, initialIndex = 0): Promise<void> {
  error.value = null;
  try {
    const detail = await getSecret(id);
    activeFieldSecret.value = detail;
    activeFieldInitialIndex.value = initialIndex;
    view.value = 'fields';
  } catch (err) {
    error.value = formatError(err);
  }
}

async function handleCopyField(payload: {
  field: SecretField;
  index: number;
  total: number;
}): Promise<void> {
  error.value = null;
  try {
    if (activeFieldSecret.value && payload.index + 1 < payload.total) {
      fieldSession = {
        secretId: activeFieldSecret.value.id,
        nextIndex: payload.index + 1,
        expiresAt: Date.now() + 30_000,
      };
    } else {
      fieldSession = null;
    }
    showToast(`Đã copy ${payload.field.key} — tự xóa sau ${settings.value.clipboardClearSecs}s`, 550);
    await copyTextToClipboard(payload.field.value, 450);
  } catch (err) {
    error.value = formatError(err);
  }
}

async function handleCopyAllFromFields(): Promise<void> {
  if (!activeFieldSecret.value) return;
  fieldSession = null;
  error.value = null;
  try {
    showToast(`Đã copy toàn bộ — tự xóa sau ${settings.value.clipboardClearSecs}s`, 600);
    await copySecretToClipboard(activeFieldSecret.value.id, 500);
  } catch (err) {
    error.value = formatError(err);
  }
}

function handleBackFromFields(): void {
  fieldSession = null;
  activeFieldSecret.value = null;
  view.value = 'search';
  focusCurrentView();
}

function handleEditFromFields(): void {
  if (!activeFieldSecret.value) return;
  fieldSession = null;
  editingSecret.value = activeFieldSecret.value;
  activeFieldSecret.value = null;
  formMode.value = 'edit';
  view.value = 'form';
  focusCurrentView();
}

async function handleCopyFromPalette(id: string): Promise<void> {
  fieldSession = null;
  error.value = null;
  try {
    showToast(`Đã copy — tự xóa sau ${settings.value.clipboardClearSecs}s`, 600);
    await copySecretToClipboard(id, 500);
  } catch (err) {
    error.value = formatError(err);
  }
}

async function handleCopyFromInspector(id: string): Promise<void> {
  error.value = null;
  try {
    showToast(`Đã copy — tự xóa sau ${settings.value.clipboardClearSecs}s`, 600);
    await copySecretToClipboard(id, 500);
  } catch (err) {
    error.value = formatError(err);
  }
}

async function handleCopyLine(value: string): Promise<void> {
  error.value = null;
  try {
    await copyTextToClipboard(value);
    showToast(`Đã copy giá trị — tự xóa sau ${settings.value.clipboardClearSecs}s`);
  } catch (err) {
    error.value = formatError(err);
  }
}

function handleCreate(): void {
  error.value = null;
  formMode.value = 'create';
  editingSecret.value = null;
  view.value = 'form';
  focusCurrentView();
}

async function handleEdit(id: string): Promise<void> {
  error.value = null;
  try {
    const detail = await getSecret(id);
    editingSecret.value = detail;
    formMode.value = 'edit';
    view.value = 'form';
    focusCurrentView();
  } catch (err) {
    error.value = formatError(err);
  }
}

async function handleSaveCreate(input: CreateSecretInput): Promise<void> {
  saving.value = true;
  error.value = null;
  try {
    const created = await createSecret(input);
    secrets.value = [created, ...secrets.value];
    view.value = 'search';
    showToast('Đã thêm secret mới.');
    focusCurrentView();
  } catch (err) {
    error.value = formatError(err);
  } finally {
    saving.value = false;
  }
}

async function handleSaveUpdate(input: UpdateSecretInput): Promise<void> {
  saving.value = true;
  error.value = null;
  try {
    const updated = await updateSecret(input);
    secrets.value = secrets.value.map((item) => (item.id === updated.id ? updated : item));
    editingSecret.value = null;
    view.value = 'search';
    showToast('Đã cập nhật secret.');
    focusCurrentView();
  } catch (err) {
    error.value = formatError(err);
  } finally {
    saving.value = false;
  }
}

async function handleDelete(id: string): Promise<void> {
  saving.value = true;
  error.value = null;
  try {
    await deleteSecret(id);
    secrets.value = secrets.value.filter((item) => item.id !== id);
    editingSecret.value = null;
    view.value = 'search';
    showToast('Đã xóa secret.');
    focusCurrentView();
  } catch (err) {
    error.value = formatError(err);
  } finally {
    saving.value = false;
  }
}

async function handleDeleteMany(ids: string[]): Promise<void> {
  if (ids.length === 0) return;
  saving.value = true;
  error.value = null;
  try {
    const deletedCount = await deleteSecrets(ids);
    const deletedSet = new Set(ids);
    secrets.value = secrets.value.filter((item) => !deletedSet.has(item.id));
    showToast(`Đã xóa ${deletedCount} secret.`);
    focusCurrentView();
  } catch (err) {
    error.value = formatError(err);
  } finally {
    saving.value = false;
  }
}

function handleCancelForm(): void {
  error.value = null;
  editingSecret.value = null;
  view.value = 'search';
  focusCurrentView();
}

async function handleLock(): Promise<void> {
  error.value = null;
  toast.value = null;
  try {
    const nextStatus = await lockVault();
    status.value = nextStatus;
  } catch (err) {
    error.value = formatError(err);
  } finally {
    secrets.value = [];
    editingSecret.value = null;
    view.value = 'unlock';
    focusCurrentView();
  }
}

async function handleSeed(): Promise<void> {
  seeding.value = true;
  error.value = null;
  try {
    secrets.value = await seedDevSecrets();
    showToast('Đã nạp dữ liệu mẫu DevOps.');
    focusCurrentView();
  } catch (err) {
    error.value = formatError(err);
  } finally {
    seeding.value = false;
  }
}

function handleOpenSettings(): void {
  error.value = null;
  view.value = 'settings';
}

async function handleUpdateSettings(next: AppSettings): Promise<void> {
  error.value = null;
  try {
    const saved = await updateSettings(next);
    settings.value = saved;
    applyTheme(saved.theme);
  } catch (err) {
    error.value = formatError(err);
  }
}

function handleOpenChangePassword(): void {
  error.value = null;
  view.value = 'change-password';
  focusCurrentView();
}

async function handleChangePasswordSubmit(
  currentPassword: string,
  newPassword: string,
): Promise<void> {
  saving.value = true;
  error.value = null;
  try {
    await changeMasterPassword(currentPassword, newPassword);
    view.value = 'settings';
    showToast('Đã cập nhật mật khẩu chính.');
  } catch (err) {
    error.value = formatError(err);
  } finally {
    saving.value = false;
  }
}

function handleOpenBackup(): void {
  error.value = null;
  view.value = 'backup';
}

async function handleRestored(): Promise<void> {
  await loadSettings();
  await refreshVaultState();
  if (view.value === 'search') {
    showToast('Đã khôi phục vault.');
  }
}

async function handleHide(): Promise<void> {
  try {
    await hideWindow();
  } catch {
  }
}

function handleContextMenu(event: MouseEvent): void {
  event.preventDefault();
}

function handleGlobalBrowserKeys(event: KeyboardEvent): void {
  if (
    event.key === 'F5' ||
    (event.ctrlKey && (event.key.toLowerCase() === 'r' || event.key.toLowerCase() === 'p'))
  ) {
    event.preventDefault();
  }
}

onMounted(async () => {
  window.addEventListener('contextmenu', handleContextMenu);
  window.addEventListener('keydown', handleGlobalBrowserKeys);
  unlistenSummon = await onSummon(() => {
    error.value = null;
    toast.value = null;
    if (status.value.unlocked && fieldSession && Date.now() < fieldSession.expiresAt) {
      const { secretId, nextIndex } = fieldSession;
      void handleOpenFields(secretId, nextIndex);
      return;
    }
    fieldSession = null;
    if (view.value === 'fields') {
      activeFieldSecret.value = null;
      view.value = 'search';
    }
    focusCurrentView();
  });
  unlistenLocked = await onVaultLocked(() => {
    secrets.value = [];
    editingSecret.value = null;
    activeFieldSecret.value = null;
    fieldSession = null;
    error.value = null;
    toast.value = null;
    status.value = { ...status.value, unlocked: false };
    view.value = 'unlock';
    focusCurrentView();
  });
  await loadSettings();
  await refreshVaultState();
});

onUnmounted(() => {
  window.removeEventListener('contextmenu', handleContextMenu);
  window.removeEventListener('keydown', handleGlobalBrowserKeys);
  if (unlistenSummon) unlistenSummon();
  if (unlistenLocked) unlistenLocked();
  if (toastTimer) clearTimeout(toastTimer);
});
</script>

<template>
  <main
    class="h-screen w-screen overflow-hidden rounded-[12px] border border-outline bg-surface text-on-surface"
  >
    <VaultUnlockView
      v-if="view === 'unlock'"
      ref="unlockViewRef"
      :initialized="status.initialized"
      :loading="loading"
      :error="error"
      @submit="handleUnlockSubmit"
      @hide="handleHide"
    />

    <CommandPaletteView
      v-else-if="view === 'search'"
      ref="paletteViewRef"
      :secrets="secrets"
      :is-dev="status.isDev"
      :seeding="seeding"
      :toast="toast"
      @copy="handleCopyFromPalette"
      @open-fields="handleOpenFields"
      @copy-full-from-inspector="handleCopyFromInspector"
      @copy-line="handleCopyLine"
      @create="handleCreate"
      @edit="handleEdit"
      @delete-many="handleDeleteMany"
      @lock="handleLock"
      @seed="handleSeed"
      @settings="handleOpenSettings"
      @hide="handleHide"
    />

    <FieldPickerView
      v-else-if="view === 'fields' && activeFieldSecret"
      :secret="activeFieldSecret"
      :initial-index="activeFieldInitialIndex"
      :toast="toast"
      @copy-field="handleCopyField"
      @copy-all="handleCopyAllFromFields"
      @edit="handleEditFromFields"
      @back="handleBackFromFields"
    />

    <QuickEditView
      v-else-if="view === 'form'"
      ref="formViewRef"
      :mode="formMode"
      :initial-secret="editingSecret"
      :saving="saving"
      :error="error"
      @save-create="handleSaveCreate"
      @save-update="handleSaveUpdate"
      @delete="handleDelete"
      @cancel="handleCancelForm"
    />

    <SettingsView
      v-else-if="view === 'settings'"
      :settings="settings"
      :error="error"
      @update-settings="handleUpdateSettings"
      @open-change-password="handleOpenChangePassword"
      @open-backup="handleOpenBackup"
      @back="view = 'search'; focusCurrentView()"
    />

    <ChangePasswordView
      v-else-if="view === 'change-password'"
      ref="changePasswordRef"
      :saving="saving"
      :error="error"
      @submit="handleChangePasswordSubmit"
      @cancel="error = null; view = 'settings'"
    />

    <BackupRestoreView
      v-else-if="view === 'backup'"
      @restored="handleRestored"
      @back="error = null; view = 'settings'"
    />
  </main>
</template>
