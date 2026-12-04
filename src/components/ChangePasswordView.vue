<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref } from 'vue';
import { evaluatePasswordStrength } from '../utils/passwordStrength';
import AppIcon from './AppIcon.vue';

const props = defineProps<{
  saving?: boolean;
  error?: string | null;
}>();

const emit = defineEmits<{
  (e: 'submit', currentPassword: string, newPassword: string): void;
  (e: 'cancel'): void;
}>();

const currentPassword = ref('');
const newPassword = ref('');
const confirmPassword = ref('');
const showCurrent = ref(false);
const showNew = ref(false);
const showConfirm = ref(false);
const currentInputRef = ref<HTMLInputElement | null>(null);

const strength = computed(() => evaluatePasswordStrength(newPassword.value));

const passwordMismatch = computed(() => {
  if (!confirmPassword.value) return false;
  return newPassword.value !== confirmPassword.value;
});

const passwordMatched = computed(() => {
  if (!newPassword.value || !confirmPassword.value) return false;
  return newPassword.value === confirmPassword.value;
});

const canSubmit = computed(() => {
  if (props.saving) return false;
  if (!currentPassword.value || newPassword.value.length < 4) return false;
  return newPassword.value === confirmPassword.value;
});

function focusInput(): void {
  currentInputRef.value?.focus();
}

function handleSubmit(): void {
  if (!canSubmit.value) return;
  emit('submit', currentPassword.value, newPassword.value);
}

function handleKeydown(e: KeyboardEvent): void {
  if (e.key === 'Escape') {
    e.preventDefault();
    e.stopPropagation();
    emit('cancel');
    return;
  }
  if ((e.ctrlKey || e.metaKey) && e.key === 'Enter') {
    e.preventDefault();
    e.stopPropagation();
    handleSubmit();
  }
}

onMounted(() => {
  focusInput();
  window.addEventListener('keydown', handleKeydown);
});

onUnmounted(() => {
  window.removeEventListener('keydown', handleKeydown);
});

defineExpose({ focusInput });
</script>

<template>
  <form class="flex flex-col h-full w-full" @submit.prevent="handleSubmit">
    <header class="h-12 shrink-0 px-4 border-b border-outline flex items-center justify-between">
      <div class="flex items-center gap-2.5">
        <button
          type="button"
          class="h-7 px-2 rounded-[6px] bg-surface-subtle border border-outline flex items-center gap-1 text-[11px] text-on-surface-subtle hover:text-on-surface transition-colors duration-fast"
          @click="emit('cancel')"
        >
          <AppIcon name="arrow_back" :size="14" />
          <kbd class="font-mono text-[10px]">Esc</kbd>
        </button>
        <span class="text-[14px] font-semibold text-on-surface">Đổi mật khẩu chính</span>
      </div>
      <span class="text-[11px] font-mono text-on-surface-muted">AES-256-GCM · Re-encrypt</span>
    </header>

    <main class="flex-1 overflow-y-auto palette-scroll px-6 py-4 flex flex-col justify-center">
      <div class="mx-auto w-full max-w-[420px] flex flex-col gap-3">
        <div class="flex flex-col gap-1">
          <label class="text-[12px] font-medium text-on-surface-subtle">Mật khẩu hiện tại</label>
          <div class="relative flex items-center">
            <input
              ref="currentInputRef"
              v-model="currentPassword"
              :type="showCurrent ? 'text' : 'password'"
              autocomplete="off"
              placeholder="Nhập mật khẩu chính hiện tại..."
              :disabled="saving"
              class="w-full h-9 pl-3 pr-9 rounded-[6px] bg-surface-elevated border font-mono text-[13px] text-on-surface placeholder:text-on-surface-muted/70 outline-none transition-colors duration-fast"
              :class="error ? 'border-error focus:border-error' : 'border-outline focus:border-accent'"
            />
            <button
              type="button"
              tabindex="-1"
              class="absolute right-2.5 text-on-surface-muted hover:text-on-surface transition-colors"
              @click="showCurrent = !showCurrent"
            >
              <AppIcon :name="showCurrent ? 'visibility_off' : 'visibility'" :size="16" />
            </button>
          </div>
          <p v-if="error" role="alert" class="text-[11px] text-error flex items-center gap-1 mt-0.5">
            <AppIcon name="error" :size="13" />
            <span>{{ error }}</span>
          </p>
        </div>

        <div class="flex flex-col gap-1">
          <label class="text-[12px] font-medium text-on-surface-subtle">Mật khẩu mới</label>
          <div class="relative flex items-center">
            <input
              v-model="newPassword"
              :type="showNew ? 'text' : 'password'"
              autocomplete="off"
              placeholder="Tối thiểu 4 ký tự..."
              :disabled="saving"
              class="w-full h-9 pl-3 pr-9 rounded-[6px] bg-surface-elevated border border-outline focus:border-accent font-mono text-[13px] text-on-surface placeholder:text-on-surface-muted/70 outline-none transition-colors duration-fast"
            />
            <button
              type="button"
              tabindex="-1"
              class="absolute right-2.5 text-on-surface-muted hover:text-on-surface transition-colors"
              @click="showNew = !showNew"
            >
              <AppIcon :name="showNew ? 'visibility_off' : 'visibility'" :size="16" />
            </button>
          </div>
          <div class="flex items-center gap-2 mt-1">
            <div class="grid grid-cols-4 gap-1 flex-1">
              <span
                v-for="idx in 4"
                :key="idx"
                class="h-1 rounded-full transition-colors duration-fast"
                :class="idx <= strength.score ? strength.barClass : 'bg-outline'"
              />
            </div>
            <span class="text-[11px] font-medium shrink-0" :class="strength.textClass">
              {{ strength.label }}
            </span>
          </div>
        </div>

        <div class="flex flex-col gap-1">
          <label class="text-[12px] font-medium text-on-surface-subtle">Xác nhận mật khẩu mới</label>
          <div class="relative flex items-center">
            <input
              v-model="confirmPassword"
              :type="showConfirm ? 'text' : 'password'"
              autocomplete="off"
              placeholder="Nhập lại mật khẩu mới..."
              :disabled="saving"
              class="w-full h-9 pl-3 pr-9 rounded-[6px] bg-surface-elevated border font-mono text-[13px] text-on-surface placeholder:text-on-surface-muted/70 outline-none transition-colors duration-fast"
              :class="
                passwordMismatch
                  ? 'border-error focus:border-error'
                  : passwordMatched
                    ? 'border-success/60 focus:border-success'
                    : 'border-outline focus:border-accent'
              "
            />
            <button
              type="button"
              tabindex="-1"
              class="absolute right-2.5 text-on-surface-muted hover:text-on-surface transition-colors"
              @click="showConfirm = !showConfirm"
            >
              <AppIcon :name="showConfirm ? 'visibility_off' : 'visibility'" :size="16" />
            </button>
          </div>
          <p v-if="passwordMismatch" class="text-[11px] text-error flex items-center gap-1">
            <AppIcon name="error" :size="13" />
            <span>Mật khẩu chưa khớp</span>
          </p>
          <p v-else-if="passwordMatched" class="text-[11px] text-success flex items-center gap-1">
            <AppIcon name="check_circle" :size="13" />
            <span>Mật khẩu khớp</span>
          </p>
        </div>

        <div class="px-3 py-2 rounded-[6px] bg-warning/10 border border-warning/30 text-warning text-[12px] flex items-center gap-2">
          <AppIcon name="info" :size="15" />
          <span>Toàn bộ secret sẽ được mã hóa lại cục bộ bằng khóa mới.</span>
        </div>
      </div>
    </main>

    <footer class="h-12 shrink-0 px-4 border-t border-outline bg-surface-elevated/60 flex items-center justify-between">
      <button
        type="button"
        class="h-8 px-3 rounded-[6px] border border-outline bg-surface-subtle text-[12px] text-on-surface-subtle hover:text-on-surface flex items-center gap-1.5 transition-colors duration-fast"
        @click="emit('cancel')"
      >
        <kbd class="font-mono text-[10px]">Esc</kbd>
        <span>Hủy</span>
      </button>

      <button
        type="submit"
        :disabled="!canSubmit"
        class="h-8 px-3.5 rounded-[6px] bg-primary text-on-primary text-[12px] font-medium flex items-center gap-2 hover:brightness-110 disabled:opacity-45 disabled:cursor-not-allowed transition-all duration-fast"
      >
        <span>{{ saving ? 'Đang mã hóa lại...' : 'Cập nhật mật khẩu' }}</span>
        <kbd class="font-mono text-[10px] px-1.5 py-0.5 rounded bg-black/20">Ctrl+Enter</kbd>
      </button>
    </footer>
  </form>
</template>
