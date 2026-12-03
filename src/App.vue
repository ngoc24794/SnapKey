<script setup lang="ts">
import { nextTick, onMounted, onUnmounted, ref } from 'vue';
import type { UnlistenFn } from '@tauri-apps/api/event';
import {
  copySecretToClipboard,
  createSecret,
  deleteSecret,
  getSecret,
  hideWindow,
  initVault,
  listSecrets,
  lockVault,
  onSummon,
  onVaultLocked,
  seedDevSecrets,
  unlockVault,
  updateSecret,
  vaultStatus,
} from './api';
import SearchView from './components/SearchView.vue';
import SecretFormView from './components/SecretFormView.vue';
import UnlockView from './components/UnlockView.vue';
import type { SecretDetail, SecretSummary, SecretType, VaultStatus } from './types';

type ViewMode = 'unlock' | 'search' | 'form';

const view = ref<ViewMode>('unlock');
const status = ref<VaultStatus>({
  initialized: true,
  unlocked: false,
  isDev: false,
});
const secrets = ref<SecretSummary[]>([]);
const formMode = ref<'create' | 'edit'>('create');
const editingSecret = ref<SecretDetail | null>(null);

const loading = ref(false);
const saving = ref(false);
const seeding = ref(false);
const error = ref<string | null>(null);
const toast = ref<string | null>(null);

const unlockViewRef = ref<InstanceType<typeof UnlockView> | null>(null);
const searchViewRef = ref<InstanceType<typeof SearchView> | null>(null);
const formViewRef = ref<InstanceType<typeof SecretFormView> | null>(null);

let unlistenSummon: UnlistenFn | null = null;
let unlistenLocked: UnlistenFn | null = null;
let toastTimer: ReturnType<typeof setTimeout> | null = null;

function formatError(err: unknown): string {
  if (typeof err === 'string') {
    return err;
  }
  if (err instanceof Error) {
    return err.message;
  }
  return 'An unexpected error occurred.';
}

function showToast(message: string): void {
  toast.value = message;
  if (toastTimer) {
    clearTimeout(toastTimer);
  }
  toastTimer = setTimeout(() => {
    toast.value = null;
  }, 2500);
}

function focusCurrentView(): void {
  nextTick(() => {
    if (view.value === 'unlock') {
      unlockViewRef.value?.focusInput();
    } else if (view.value === 'search') {
      searchViewRef.value?.focusInput();
    } else if (view.value === 'form') {
      formViewRef.value?.focusInput();
    }
  });
}

async function loadSecrets(): Promise<void> {
  secrets.value = await listSecrets();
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

async function handleCopy(id: string): Promise<void> {
  error.value = null;
  try {
    await copySecretToClipboard(id);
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

async function handleSave(payload: {
  title: string;
  tags: string[];
  secretType: SecretType;
  secret: string;
}): Promise<void> {
  saving.value = true;
  error.value = null;
  try {
    if (formMode.value === 'edit' && editingSecret.value) {
      const updated = await updateSecret({
        id: editingSecret.value.id,
        ...payload,
      });
      secrets.value = secrets.value.map((item) =>
        item.id === updated.id ? updated : item,
      );
      showToast('Secret updated.');
    } else {
      const created = await createSecret(payload);
      secrets.value = [created, ...secrets.value];
      showToast('Secret created.');
    }
    editingSecret.value = null;
    view.value = 'search';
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
    showToast('Secret deleted.');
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
    showToast('Sample secrets loaded.');
    focusCurrentView();
  } catch (err) {
    error.value = formatError(err);
  } finally {
    seeding.value = false;
  }
}

async function handleHide(): Promise<void> {
  try {
    await hideWindow();
  } catch {
  }
}

function handleWindowBlur(): void {
  handleHide();
}

onMounted(async () => {
  window.addEventListener('blur', handleWindowBlur);
  unlistenSummon = await onSummon(() => {
    error.value = null;
    toast.value = null;
    focusCurrentView();
  });
  unlistenLocked = await onVaultLocked(() => {
    secrets.value = [];
    editingSecret.value = null;
    error.value = null;
    toast.value = null;
    status.value = { ...status.value, unlocked: false };
    view.value = 'unlock';
    focusCurrentView();
  });
  await refreshVaultState();
});

onUnmounted(() => {
  window.removeEventListener('blur', handleWindowBlur);
  if (unlistenSummon) {
    unlistenSummon();
  }
  if (unlistenLocked) {
    unlistenLocked();
  }
  if (toastTimer) {
    clearTimeout(toastTimer);
  }
});
</script>

<template>
  <main
    class="h-screen w-screen overflow-hidden rounded-2xl border border-slate-700/70 bg-slate-950/95 text-slate-100 shadow-2xl shadow-black/70 backdrop-blur-xl"
  >
    <UnlockView
      v-if="view === 'unlock'"
      ref="unlockViewRef"
      :initialized="status.initialized"
      :loading="loading"
      :error="error"
      @submit="handleUnlockSubmit"
      @hide="handleHide"
    />

    <SearchView
      v-else-if="view === 'search'"
      ref="searchViewRef"
      :secrets="secrets"
      :is-dev="status.isDev"
      :seeding="seeding"
      :error="error"
      :toast="toast"
      @copy="handleCopy"
      @create="handleCreate"
      @edit="handleEdit"
      @lock="handleLock"
      @seed="handleSeed"
      @hide="handleHide"
    />

    <SecretFormView
      v-else
      ref="formViewRef"
      :mode="formMode"
      :initial-secret="editingSecret"
      :saving="saving"
      :error="error"
      @save="handleSave"
      @delete="handleDelete"
      @cancel="handleCancelForm"
    />
  </main>
</template>
