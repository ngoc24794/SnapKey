<script setup lang="ts">
import { onMounted, onUnmounted, ref } from 'vue';
import { getVaultInfo, openVaultFolder, setBlurSuppressed } from '../api';
import type { AppSettings, ThemeMode, VaultInfo } from '../types';
import AppIcon from './AppIcon.vue';

type SettingsTab = 'general' | 'security' | 'data';

const props = defineProps<{
  settings: AppSettings;
  error?: string | null;
}>();

const emit = defineEmits<{
  (e: 'updateSettings', next: AppSettings): void;
  (e: 'openChangePassword'): void;
  (e: 'openBackup'): void;
  (e: 'back'): void;
}>();

const activeTab = ref<SettingsTab>('general');
const recordingHotkey = ref(false);
const hotkeyError = ref<string | null>(null);
const vaultInfo = ref<VaultInfo | null>(null);

const themeOptions: { value: ThemeMode; label: string }[] = [
  { value: 'dark', label: 'Tối' },
  { value: 'light', label: 'Sáng' },
  { value: 'system', label: 'Hệ thống' },
];

const clipboardOptions = [10, 20, 30, 60];
const autoLockOptions: { value: number; label: string }[] = [
  { value: 5, label: '5p' },
  { value: 15, label: '15p' },
  { value: 30, label: '30p' },
  { value: 0, label: 'Tắt' },
];

function formatHotkeyDisplay(hotkey: string): string {
  return hotkey.replace(/\+/g, ' + ');
}

function normalizeKeyName(e: KeyboardEvent): string | null {
  const code = e.code;
  if (code === 'Space' || e.key === ' ') return 'Space';
  if (/^Key[A-Z]$/.test(code)) return code.slice(3);
  if (/^Digit[0-9]$/.test(code)) return code.slice(5);
  if (/^F([1-9]|1[0-2])$/.test(code)) return code;
  const specialMap: Record<string, string> = {
    Comma: ',',
    Period: '.',
    Slash: '/',
    Backslash: '\\',
    Semicolon: ';',
    Quote: "'",
    BracketLeft: '[',
    BracketRight: ']',
    Minus: '-',
    Equal: '=',
    Backquote: '`',
    Tab: 'Tab',
    Enter: 'Enter',
    Backspace: 'Backspace',
    Delete: 'Delete',
    Home: 'Home',
    End: 'End',
    PageUp: 'PageUp',
    PageDown: 'PageDown',
    ArrowUp: 'Up',
    ArrowDown: 'Down',
    ArrowLeft: 'Left',
    ArrowRight: 'Right',
  };
  return specialMap[code] ?? null;
}

async function stopHotkeyRecording(): Promise<void> {
  if (!recordingHotkey.value) return;
  recordingHotkey.value = false;
  try {
    await setBlurSuppressed(false);
  } catch {
  }
}

async function toggleHotkeyRecording(): Promise<void> {
  hotkeyError.value = null;
  if (recordingHotkey.value) {
    await stopHotkeyRecording();
    return;
  }
  recordingHotkey.value = true;
  try {
    await setBlurSuppressed(true);
  } catch {
  }
}

function updateField<K extends keyof AppSettings>(key: K, value: AppSettings[K]): void {
  emit('updateSettings', {
    ...props.settings,
    [key]: value,
  });
}

async function handleOpenFolder(): Promise<void> {
  try {
    await openVaultFolder();
  } catch {
  }
}

function handleKeydown(e: KeyboardEvent): void {
  if (recordingHotkey.value) {
    e.preventDefault();
    e.stopPropagation();

    if (e.key === 'Escape' && !e.ctrlKey && !e.altKey && !e.shiftKey && !e.metaKey) {
      void stopHotkeyRecording();
      return;
    }

    if (['Control', 'Shift', 'Alt', 'Meta'].includes(e.key)) {
      return;
    }

    const modifiers: string[] = [];
    if (e.ctrlKey) modifiers.push('Ctrl');
    if (e.altKey) modifiers.push('Alt');
    if (e.shiftKey) modifiers.push('Shift');
    if (e.metaKey) modifiers.push('Super');

    if (modifiers.length === 0) {
      hotkeyError.value = 'Cần kết hợp ít nhất một phím bổ trợ (Ctrl, Alt, Shift)';
      return;
    }

    const mainKey = normalizeKeyName(e);
    if (!mainKey) {
      hotkeyError.value = 'Phím không được hỗ trợ cho phím tắt toàn cục';
      return;
    }

    const combo = [...modifiers, mainKey].join('+');
    hotkeyError.value = null;
    updateField('globalHotkey', combo);
    void stopHotkeyRecording();
    return;
  }

  if (e.key === 'Escape') {
    e.preventDefault();
    emit('back');
  }
}

onMounted(async () => {
  window.addEventListener('keydown', handleKeydown, true);
  try {
    vaultInfo.value = await getVaultInfo();
  } catch {
  }
});

onUnmounted(() => {
  window.removeEventListener('keydown', handleKeydown, true);
  if (recordingHotkey.value) {
    void setBlurSuppressed(false);
  }
});
</script>

<template>
  <div class="w-full h-full flex flex-col bg-surface text-on-surface overflow-hidden">
    <header class="h-12 shrink-0 px-4 border-b border-outline-subtle flex items-center justify-between bg-surface">
      <div class="flex items-center gap-2">
        <button
          type="button"
          aria-label="Quay lại danh sách"
          class="inline-flex items-center gap-1 px-2 py-1 rounded-[6px] text-on-surface-subtle hover:text-on-surface hover:bg-surface-subtle transition-colors duration-fast ease-out"
          @click="emit('back')"
        >
          <AppIcon name="arrow_back" :size="18" />
          <kbd class="font-mono text-[10px] font-medium px-1 py-0.5 rounded-sm bg-surface-elevated border border-outline text-on-surface-muted">Esc</kbd>
        </button>
        <h1 class="text-[15px] font-semibold tracking-[-0.1px] text-on-surface">Cài đặt</h1>
      </div>
      <span class="font-mono text-[11px] font-medium px-2 py-0.5 rounded-sm bg-surface-elevated border border-outline text-on-surface-muted">
        v0.3 · Local Vault
      </span>
    </header>

    <div class="flex-1 min-h-0 flex">
      <nav
        aria-label="Danh mục cài đặt"
        class="w-[156px] shrink-0 border-r border-outline-subtle bg-surface p-2 flex flex-col gap-1"
      >
        <button
          type="button"
          class="relative h-9 px-3 rounded-[6px] flex items-center gap-2 text-[13px] font-medium transition-colors duration-fast ease-out"
          :class="activeTab === 'general' ? 'bg-surface-active text-on-surface-active' : 'text-on-surface-subtle hover:bg-surface-elevated hover:text-on-surface'"
          @click="activeTab = 'general'"
        >
          <span
            v-if="activeTab === 'general'"
            class="absolute left-0 top-2 bottom-2 w-0.5 rounded-full bg-accent"
            aria-hidden="true"
          />
          <AppIcon name="tune" :size="17" />
          <span>Chung</span>
        </button>

        <button
          type="button"
          class="relative h-9 px-3 rounded-[6px] flex items-center gap-2 text-[13px] font-medium transition-colors duration-fast ease-out"
          :class="activeTab === 'security' ? 'bg-surface-active text-on-surface-active' : 'text-on-surface-subtle hover:bg-surface-elevated hover:text-on-surface'"
          @click="activeTab = 'security'"
        >
          <span
            v-if="activeTab === 'security'"
            class="absolute left-0 top-2 bottom-2 w-0.5 rounded-full bg-accent"
            aria-hidden="true"
          />
          <AppIcon name="shield_lock" :size="17" />
          <span>Bảo mật</span>
        </button>

        <button
          type="button"
          class="relative h-9 px-3 rounded-[6px] flex items-center gap-2 text-[13px] font-medium transition-colors duration-fast ease-out"
          :class="activeTab === 'data' ? 'bg-surface-active text-on-surface-active' : 'text-on-surface-subtle hover:bg-surface-elevated hover:text-on-surface'"
          @click="activeTab = 'data'"
        >
          <span
            v-if="activeTab === 'data'"
            class="absolute left-0 top-2 bottom-2 w-0.5 rounded-full bg-accent"
            aria-hidden="true"
          />
          <AppIcon name="database" :size="17" />
          <span>Dữ liệu</span>
        </button>
      </nav>

      <div class="flex-1 overflow-y-auto palette-scroll p-4">
        <div v-if="error" role="alert" class="mb-3 px-3 py-2 rounded-[6px] bg-error/10 border border-error/30 text-error text-[12px] flex items-center gap-1.5">
          <AppIcon name="error" :size="14" />
          <span>{{ error }}</span>
        </div>

        <div v-if="activeTab === 'general'" class="flex flex-col gap-4">
          <div class="p-3 rounded-md bg-surface-elevated border border-outline flex flex-col gap-2">
            <div class="flex items-center justify-between gap-3">
              <div class="flex flex-col gap-1">
                <span class="text-[13px] font-medium text-on-surface">Phím tắt toàn cục</span>
                <span class="text-[12px] text-on-surface-muted">Mở nhanh SnapKey từ bất kỳ cửa sổ nào</span>
              </div>
              <div class="flex items-center gap-2 shrink-0">
                <kbd
                  class="font-mono text-[11px] font-medium px-3 py-1 rounded-[6px] bg-surface border transition-colors duration-fast"
                  :class="recordingHotkey ? 'border-accent ring-1 ring-accent text-accent' : 'border-outline text-on-surface'"
                >
                  {{ recordingHotkey ? 'Đang ghi nhận phím...' : formatHotkeyDisplay(settings.globalHotkey) }}
                </kbd>
                <button
                  type="button"
                  class="h-8 px-3 rounded-[6px] bg-surface-subtle border border-outline text-[12px] text-on-surface hover:border-accent/50 transition-colors duration-fast ease-out"
                  @click="toggleHotkeyRecording"
                >
                  {{ recordingHotkey ? 'Hủy' : 'Đổi phím tắt' }}
                </button>
              </div>
            </div>
            <p v-if="hotkeyError" class="text-[11px] text-error">{{ hotkeyError }}</p>
          </div>

          <div class="p-3 rounded-md bg-surface-elevated border border-outline flex items-center justify-between gap-3">
            <div class="flex flex-col gap-1">
              <span class="text-[13px] font-medium text-on-surface">Giao diện (Theme)</span>
              <span class="text-[12px] text-on-surface-muted">Chế độ hiển thị cửa sổ nổi</span>
            </div>
            <div role="radiogroup" aria-label="Giao diện" class="grid grid-cols-3 gap-1 p-1 rounded-[6px] bg-surface border border-outline shrink-0">
              <button
                v-for="opt in themeOptions"
                :key="opt.value"
                type="button"
                class="h-7 px-3 rounded-sm text-[12px] transition-colors duration-fast ease-out"
                :class="settings.theme === opt.value ? 'bg-surface-active text-on-surface-active border border-accent/40' : 'text-on-surface-subtle hover:text-on-surface'"
                @click="updateField('theme', opt.value)"
              >
                {{ opt.label }}
              </button>
            </div>
          </div>

          <div class="p-3 rounded-md bg-surface-elevated border border-outline flex items-center justify-between gap-3">
            <div class="flex flex-col gap-1">
              <span class="text-[13px] font-medium text-on-surface">Khởi động cùng Windows</span>
              <span class="text-[12px] text-on-surface-muted">Chạy ngầm ở khay hệ thống khi mở máy</span>
            </div>
            <button
              type="button"
              role="switch"
              :aria-checked="settings.startWithWindows"
              aria-label="Khởi động cùng Windows"
              class="relative w-10 h-6 rounded-full transition-colors duration-fast ease-out shrink-0"
              :class="settings.startWithWindows ? 'bg-primary' : 'bg-surface-subtle border border-outline'"
              @click="updateField('startWithWindows', !settings.startWithWindows)"
            >
              <span
                class="absolute top-1 w-4 h-4 rounded-full transition-all duration-fast ease-out"
                :class="settings.startWithWindows ? 'left-5 bg-on-primary' : 'left-1 bg-on-surface-muted'"
              />
            </button>
          </div>
        </div>

        <div v-else-if="activeTab === 'security'" class="flex flex-col gap-4">
          <div class="p-3 rounded-md bg-surface-elevated border border-outline flex items-center justify-between gap-3">
            <div class="flex flex-col gap-1">
              <span class="text-[13px] font-medium text-on-surface">Tự xóa Clipboard</span>
              <span class="text-[12px] text-on-surface-muted">Xóa secret khỏi bộ nhớ tạm sau khi copy</span>
            </div>
            <div role="radiogroup" aria-label="Tự xóa Clipboard" class="grid grid-cols-4 gap-1 p-1 rounded-[6px] bg-surface border border-outline shrink-0">
              <button
                v-for="sec in clipboardOptions"
                :key="sec"
                type="button"
                class="h-7 px-2 rounded-sm font-mono text-[11px] font-medium transition-colors duration-fast ease-out"
                :class="settings.clipboardClearSecs === sec ? 'bg-surface-active text-on-surface-active border border-accent/40' : 'text-on-surface-subtle hover:text-on-surface'"
                @click="updateField('clipboardClearSecs', sec)"
              >
                {{ sec }}s
              </button>
            </div>
          </div>

          <div class="p-3 rounded-md bg-surface-elevated border border-outline flex items-center justify-between gap-3">
            <div class="flex flex-col gap-1">
              <span class="text-[13px] font-medium text-on-surface">Tự khóa Vault khi rảnh</span>
              <span class="text-[12px] text-on-surface-muted">Yêu cầu mật khẩu chính sau khi không dùng</span>
            </div>
            <div role="radiogroup" aria-label="Tự khóa Vault" class="grid grid-cols-4 gap-1 p-1 rounded-[6px] bg-surface border border-outline shrink-0">
              <button
                v-for="opt in autoLockOptions"
                :key="opt.value"
                type="button"
                class="h-7 px-2 rounded-sm text-[11px] font-medium transition-colors duration-fast ease-out"
                :class="[
                  opt.value > 0 ? 'font-mono' : '',
                  settings.autoLockMins === opt.value ? 'bg-surface-active text-on-surface-active border border-accent/40' : 'text-on-surface-subtle hover:text-on-surface',
                ]"
                @click="updateField('autoLockMins', opt.value)"
              >
                {{ opt.label }}
              </button>
            </div>
          </div>

          <button
            type="button"
            class="p-3 rounded-md bg-surface-elevated border border-outline hover:border-accent/50 flex items-center justify-between text-left transition-colors duration-fast ease-out"
            @click="emit('openChangePassword')"
          >
            <div class="flex flex-col gap-1">
              <span class="text-[13px] font-medium text-on-surface">Mật khẩu chính</span>
              <span class="text-[12px] text-on-surface-muted">Đổi mật khẩu và mã hóa lại toàn bộ vault bằng Argon2id</span>
            </div>
            <div class="flex items-center gap-1 text-on-surface-subtle shrink-0">
              <span class="text-[12px]">Đổi mật khẩu chính</span>
              <AppIcon name="chevron_right" :size="18" />
            </div>
          </button>
        </div>

        <div v-else class="flex flex-col gap-4">
          <div class="p-3 rounded-md bg-surface-elevated border border-outline flex flex-col gap-2">
            <div class="flex items-center justify-between">
              <span class="text-[13px] font-medium text-on-surface">Vị trí file Vault</span>
              <button
                type="button"
                class="h-8 px-2 rounded-[6px] bg-surface-subtle border border-outline inline-flex items-center gap-1 text-[12px] text-on-surface-subtle hover:text-on-surface transition-colors duration-fast ease-out"
                @click="handleOpenFolder"
              >
                <AppIcon name="folder_open" :size="16" />
                <span>Mở thư mục</span>
              </button>
            </div>
            <div class="px-3 py-2 rounded-[6px] bg-surface border border-outline-subtle font-mono text-[11px] font-medium text-on-surface-subtle truncate">
              {{ vaultInfo?.vaultPath ?? '%APPDATA%\\SnapKey\\vault.db' }}
            </div>
          </div>

          <button
            type="button"
            class="p-3 rounded-md bg-surface-elevated border border-outline hover:border-accent/50 flex items-center justify-between text-left transition-colors duration-fast ease-out"
            @click="emit('openBackup')"
          >
            <div class="flex flex-col gap-1">
              <span class="text-[13px] font-medium text-on-surface">Sao lưu &amp; Khôi phục</span>
              <span class="text-[12px] text-on-surface-muted">Xuất bản sao lưu .snapkey mã hóa hoặc khôi phục từ file</span>
            </div>
            <div class="flex items-center gap-1 text-on-surface-subtle shrink-0">
              <span class="text-[12px]">Mở trình quản lý</span>
              <AppIcon name="chevron_right" :size="18" />
            </div>
          </button>
        </div>
      </div>
    </div>

    <footer class="h-8 shrink-0 px-4 border-t border-outline-subtle bg-surface-elevated/60 flex items-center justify-between text-[12px] text-on-surface-muted">
      <div class="flex items-center gap-2">
        <span class="w-2 h-2 rounded-full bg-success" aria-hidden="true" />
        <span>Tự động lưu thay đổi</span>
      </div>
      <span class="inline-flex items-center gap-1">
        <kbd class="font-mono text-[10px] font-medium px-1 py-0.5 rounded-sm bg-surface-subtle border border-outline text-on-surface-subtle">Esc</kbd>
        <span>Quay lại</span>
      </span>
    </footer>
  </div>
</template>
