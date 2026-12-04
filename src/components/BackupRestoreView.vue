<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref } from 'vue';
import {
  exportVaultBackup,
  getVaultInfo,
  pickBackupFile,
  restoreVaultBackup,
  setBlurSuppressed,
} from '../api';
import type { BackupFileInfo, VaultInfo } from '../types';
import AppIcon from './AppIcon.vue';

const emit = defineEmits<{
  (e: 'restored'): void;
  (e: 'back'): void;
}>();

const vaultInfo = ref<VaultInfo | null>(null);
const selectedFile = ref<BackupFileInfo | null>(null);
const busy = ref(false);
const error = ref<string | null>(null);
const toast = ref<string | null>(null);

const formattedSizeKb = computed(() => {
  if (!vaultInfo.value) return '0.0 KB';
  return `${(vaultInfo.value.fileSizeBytes / 1024).toFixed(1)} KB`;
});

const formattedLastBackup = computed(() => {
  const raw = vaultInfo.value?.lastBackupAt;
  if (!raw) return 'Chưa có';
  const d = new Date(raw);
  if (Number.isNaN(d.getTime())) return raw;
  return d.toLocaleString('vi-VN');
});

function formatBytesKb(bytes: number): string {
  return `${(bytes / 1024).toFixed(1)} KB`;
}

function formatError(err: unknown): string {
  if (typeof err === 'string') return err;
  if (err instanceof Error) return err.message;
  return 'Thao tác thất bại.';
}

async function loadVaultInfo(): Promise<void> {
  try {
    vaultInfo.value = await getVaultInfo();
  } catch (err) {
    error.value = formatError(err);
  }
}

async function handleExport(): Promise<void> {
  if (busy.value) return;
  busy.value = true;
  error.value = null;
  toast.value = null;
  try {
    await setBlurSuppressed(true);
    const exported = await exportVaultBackup();
    if (exported) {
      toast.value = `Đã xuất bản sao lưu: ${exported.fileName}`;
      await loadVaultInfo();
    }
  } catch (err) {
    error.value = formatError(err);
  } finally {
    await setBlurSuppressed(false).catch(() => {});
    busy.value = false;
  }
}

async function handlePickFile(): Promise<void> {
  if (busy.value) return;
  busy.value = true;
  error.value = null;
  toast.value = null;
  try {
    await setBlurSuppressed(true);
    const picked = await pickBackupFile();
    if (picked) {
      selectedFile.value = picked;
    }
  } catch (err) {
    error.value = formatError(err);
  } finally {
    await setBlurSuppressed(false).catch(() => {});
    busy.value = false;
  }
}

async function handleRestore(): Promise<void> {
  if (busy.value || !selectedFile.value) return;
  busy.value = true;
  error.value = null;
  toast.value = null;
  try {
    await restoreVaultBackup(selectedFile.value.path);
    selectedFile.value = null;
    toast.value = 'Khôi phục vault thành công.';
    emit('restored');
  } catch (err) {
    error.value = formatError(err);
  } finally {
    busy.value = false;
  }
}

function handleKeydown(e: KeyboardEvent): void {
  if (e.key === 'Escape') {
    e.preventDefault();
    e.stopPropagation();
    emit('back');
  }
}

onMounted(() => {
  loadVaultInfo();
  window.addEventListener('keydown', handleKeydown);
});

onUnmounted(() => {
  window.removeEventListener('keydown', handleKeydown);
});
</script>

<template>
  <div class="flex flex-col h-full w-full">
    <header class="h-12 shrink-0 px-4 border-b border-outline flex items-center justify-between">
      <div class="flex items-center gap-2.5">
        <button
          type="button"
          class="h-7 px-2 rounded-[6px] bg-surface-subtle border border-outline flex items-center gap-1 text-[11px] text-on-surface-subtle hover:text-on-surface transition-colors duration-fast"
          @click="emit('back')"
        >
          <AppIcon name="arrow_back" :size="14" />
          <kbd class="font-mono text-[10px]">Esc</kbd>
        </button>
        <span class="text-[14px] font-semibold text-on-surface">Sao lưu &amp; Khôi phục</span>
      </div>
      <span class="text-[11px] font-mono text-on-surface-muted">Encrypted Vault Backup</span>
    </header>

    <main class="flex-1 overflow-y-auto palette-scroll p-4 flex flex-col gap-3.5">
      <div
        v-if="error"
        role="alert"
        class="px-3 py-2 rounded-[6px] bg-error/10 border border-error/30 text-error text-[12px] flex items-center gap-2"
      >
        <AppIcon name="error" :size="14" />
        <span>{{ error }}</span>
      </div>

      <div
        v-if="toast"
        role="status"
        class="px-3 py-2 rounded-[6px] bg-success/10 border border-success/30 text-success text-[12px] flex items-center gap-2"
      >
        <AppIcon name="check_circle" :size="14" />
        <span>{{ toast }}</span>
      </div>

      <section class="p-4 rounded-md bg-surface-elevated border border-outline flex flex-col gap-3">
        <div class="flex items-start justify-between gap-3">
          <div class="flex items-start gap-2.5">
            <div class="w-8 h-8 rounded-[6px] bg-accent/15 text-accent flex items-center justify-center shrink-0">
              <AppIcon name="cloud_download" :size="17" />
            </div>
            <div class="flex flex-col gap-0.5">
              <h2 class="text-[13px] font-semibold text-on-surface">Sao lưu Vault (Export)</h2>
              <p class="text-[12px] text-on-surface-muted">
                Xuất tệp SQLite đã mã hóa AES-256-GCM để lưu trữ an toàn.
              </p>
            </div>
          </div>

          <button
            type="button"
            :disabled="busy"
            class="h-8 px-3 rounded-[6px] bg-primary text-on-primary text-[12px] font-medium flex items-center gap-1.5 shrink-0 hover:brightness-110 disabled:opacity-50 transition-all duration-fast"
            @click="handleExport"
          >
            <AppIcon name="download" :size="15" />
            <span>Xuất bản sao lưu</span>
          </button>
        </div>

        <div class="grid grid-cols-3 gap-2 pt-2 border-t border-outline-subtle text-[11px]">
          <div class="flex flex-col gap-0.5">
            <span class="text-on-surface-muted">Số lượng Secret</span>
            <span class="font-mono font-medium text-on-surface">
              {{ vaultInfo ? `${vaultInfo.secretCount} mục` : '—' }}
            </span>
          </div>
          <div class="flex flex-col gap-0.5">
            <span class="text-on-surface-muted">Dung lượng Vault</span>
            <span class="font-mono font-medium text-on-surface">{{ formattedSizeKb }}</span>
          </div>
          <div class="flex flex-col gap-0.5">
            <span class="text-on-surface-muted">Sao lưu gần nhất</span>
            <span class="font-mono font-medium text-on-surface truncate">{{ formattedLastBackup }}</span>
          </div>
        </div>
      </section>

      <section class="p-4 rounded-md bg-surface-elevated border border-outline flex flex-col gap-3">
        <div class="flex items-start gap-2.5">
          <div class="w-8 h-8 rounded-[6px] bg-warning/15 text-warning flex items-center justify-center shrink-0">
            <AppIcon name="restore_page" :size="17" />
          </div>
          <div class="flex flex-col gap-0.5">
            <h2 class="text-[13px] font-semibold text-on-surface">Khôi phục Vault (Import / Restore)</h2>
            <p class="text-[12px] text-on-surface-muted">
              Chọn tệp sao lưu hợp lệ. Dữ liệu hiện tại sẽ được thay thế sau khi xác nhận.
            </p>
          </div>
        </div>

        <button
          v-if="!selectedFile"
          type="button"
          :disabled="busy"
          class="w-full py-4 px-4 rounded-[6px] border border-dashed border-outline bg-surface-subtle/60 hover:border-accent/60 hover:bg-surface-active/40 flex flex-col items-center justify-center gap-1.5 text-center transition-colors duration-fast disabled:opacity-50"
          @click="handlePickFile"
        >
          <AppIcon name="upload_file" :size="20" class="text-accent" />
          <span class="text-[12px] font-medium text-on-surface">Chọn tệp sao lưu (.db / .snapkey)</span>
          <span class="text-[11px] text-on-surface-muted">Mở hộp thoại chọn tệp trên Windows</span>
        </button>

        <div
          v-else
          class="p-3 rounded-[6px] bg-surface border border-warning/40 flex items-center justify-between gap-3"
        >
          <div class="min-w-0 flex flex-col gap-0.5">
            <span class="text-[12px] font-mono font-medium text-on-surface truncate">
              {{ selectedFile.fileName }}
            </span>
            <span class="text-[11px] font-mono text-on-surface-muted">
              {{ formatBytesKb(selectedFile.sizeBytes) }}
            </span>
          </div>

          <div class="flex items-center gap-2 shrink-0">
            <button
              type="button"
              :disabled="busy"
              class="h-7 px-2.5 rounded-[6px] border border-outline bg-surface-subtle text-[11px] text-on-surface-subtle hover:text-on-surface transition-colors"
              @click="selectedFile = null"
            >
              Hủy
            </button>
            <button
              type="button"
              :disabled="busy"
              class="h-7 px-2.5 rounded-[6px] bg-warning text-black text-[11px] font-semibold flex items-center gap-1 hover:brightness-110 disabled:opacity-50 transition-all"
              @click="handleRestore"
            >
              <AppIcon name="warning" :size="13" />
              <span>Ghi đè vault hiện tại?</span>
            </button>
          </div>
        </div>
      </section>
    </main>

    <footer class="h-8 shrink-0 px-4 border-t border-outline bg-surface-elevated/60 flex items-center justify-between text-[11px] text-on-surface-muted">
      <span>Dữ liệu được mã hóa đầu cuối trên thiết bị</span>
      <span class="flex items-center gap-1.5">
        <kbd class="font-mono text-[10px] px-1.5 py-0.5 rounded bg-surface-subtle border border-outline">Esc</kbd>
        <span>Quay lại</span>
      </span>
    </footer>
  </div>
</template>
