<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref } from 'vue';
import AppIcon from './AppIcon.vue';
import { evaluatePasswordStrength } from '../utils/passwordStrength';

const props = defineProps<{
  initialized: boolean;
  loading?: boolean;
  error?: string | null;
}>();

const emit = defineEmits<{
  (e: 'submit', password: string): void;
  (e: 'hide'): void;
}>();

const password = ref('');
const confirmPassword = ref('');
const showPassword = ref(false);
const showConfirm = ref(false);
const inputRef = ref<HTMLInputElement | null>(null);

const isFirstTimeSetup = computed(() => !props.initialized);

const strength = computed(() => evaluatePasswordStrength(password.value));

const passwordMismatch = computed(() => {
  if (!isFirstTimeSetup.value || !confirmPassword.value) return false;
  return password.value !== confirmPassword.value;
});

const canSubmit = computed(() => {
  if (!password.value || props.loading) return false;
  if (isFirstTimeSetup.value) {
    return password.value === confirmPassword.value && password.value.length >= 4;
  }
  return true;
});

function focusInput(): void {
  inputRef.value?.focus();
}

function handleSubmit(): void {
  if (!canSubmit.value) return;
  emit('submit', password.value);
}

function handleKeydown(e: KeyboardEvent): void {
  if (e.key === 'Escape') {
    e.preventDefault();
    emit('hide');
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
  <div class="w-full h-full flex flex-col justify-between bg-surface text-on-surface">
    <div class="h-8 shrink-0 px-4 flex items-center justify-between border-b border-outline-subtle bg-surface">
      <div class="flex items-center gap-2">
        <span class="w-2 h-2 rounded-full bg-warning" aria-hidden="true" />
        <span class="text-[11px] font-medium tracking-[0.2px] text-on-surface-muted">Vault đang khóa</span>
      </div>
      <span class="font-mono text-[11px] font-medium text-on-surface-muted">AES-256-GCM · Local</span>
    </div>

    <div class="flex-1 flex flex-col items-center justify-center px-6">
      <form class="w-full max-w-[360px] flex flex-col gap-5" @submit.prevent="handleSubmit">
        <div class="flex flex-col items-center gap-2 text-center">
          <div class="w-10 h-10 rounded-md bg-surface-elevated border border-outline flex items-center justify-center text-accent">
            <AppIcon name="key_vertical" :size="22" />
          </div>
          <div class="flex flex-col gap-1">
            <h1 class="text-[18px] leading-6 font-semibold tracking-[-0.2px] text-on-surface">SnapKey</h1>
            <p class="text-[12px] leading-4 text-on-surface-subtle">
              {{ isFirstTimeSetup ? 'Khởi tạo mật khẩu chính cho vault mới' : 'Nhập mật khẩu chính để mở khóa vault cục bộ' }}
            </p>
          </div>
        </div>

        <div class="flex flex-col gap-3">
          <div class="flex flex-col gap-1">
            <label for="master-pw" class="text-[11px] font-medium tracking-[0.2px] text-on-surface-subtle">
              Mật khẩu chính
            </label>
            <div class="relative flex items-center">
              <input
                id="master-pw"
                ref="inputRef"
                v-model="password"
                :type="showPassword ? 'text' : 'password'"
                placeholder="Nhập mật khẩu chính..."
                autocomplete="current-password"
                class="w-full h-10 pl-3 pr-10 rounded-[6px] bg-surface-elevated border font-mono text-[13px] text-on-surface placeholder:text-on-surface-muted focus:outline-none transition-colors duration-fast ease-out"
                :class="error ? 'border-error focus:ring-1 focus:ring-error' : 'border-outline focus:border-accent focus:ring-1 focus:ring-accent'"
              />
              <button
                type="button"
                class="absolute right-1 w-8 h-8 rounded-[6px] flex items-center justify-center text-on-surface-muted hover:text-on-surface hover:bg-surface-subtle transition-colors duration-fast ease-out"
                :aria-label="showPassword ? 'Ẩn mật khẩu' : 'Hiện mật khẩu'"
                @click="showPassword = !showPassword"
              >
                <AppIcon :name="showPassword ? 'visibility_off' : 'visibility'" :size="18" />
              </button>
            </div>
            <div v-if="error" role="alert" class="flex items-center gap-1 text-error mt-0.5">
              <AppIcon name="error" :size="14" />
              <span class="text-[12px] leading-4">{{ error }}</span>
            </div>
          </div>

          <div v-if="isFirstTimeSetup" class="flex flex-col gap-1">
            <label for="confirm-pw" class="text-[11px] font-medium tracking-[0.2px] text-on-surface-subtle">
              Xác nhận mật khẩu
            </label>
            <div class="relative flex items-center">
              <input
                id="confirm-pw"
                v-model="confirmPassword"
                :type="showConfirm ? 'text' : 'password'"
                placeholder="Nhập lại mật khẩu chính..."
                autocomplete="new-password"
                class="w-full h-10 pl-3 pr-10 rounded-[6px] bg-surface-elevated border font-mono text-[13px] text-on-surface placeholder:text-on-surface-muted focus:outline-none transition-colors duration-fast ease-out"
                :class="passwordMismatch ? 'border-error focus:ring-1 focus:ring-error' : 'border-outline focus:border-accent focus:ring-1 focus:ring-accent'"
              />
              <button
                type="button"
                class="absolute right-1 w-8 h-8 rounded-[6px] flex items-center justify-center text-on-surface-muted hover:text-on-surface hover:bg-surface-subtle transition-colors duration-fast ease-out"
                :aria-label="showConfirm ? 'Ẩn mật khẩu xác nhận' : 'Hiện mật khẩu xác nhận'"
                @click="showConfirm = !showConfirm"
              >
                <AppIcon :name="showConfirm ? 'visibility_off' : 'visibility'" :size="18" />
              </button>
            </div>
            <div class="flex items-center justify-between pt-1">
              <div class="flex items-center gap-1">
                <span
                  v-for="i in 4"
                  :key="i"
                  class="w-6 h-1 rounded-full transition-colors duration-fast"
                  :class="i <= strength.score ? strength.barClass : 'bg-outline'"
                />
                <span class="text-[11px] font-medium ml-1" :class="strength.textClass">
                  {{ strength.label }}
                </span>
              </div>
              <span v-if="!confirmPassword" class="text-[12px] text-on-surface-muted">Nhập lại để xác nhận</span>
              <span v-else-if="passwordMismatch" class="text-[12px] text-error">Mật khẩu chưa khớp</span>
              <span v-else class="text-[12px] text-success">Mật khẩu khớp</span>
            </div>
          </div>

          <button
            type="submit"
            :disabled="!canSubmit"
            class="w-full h-10 mt-1 inline-flex items-center justify-center gap-2 px-3 rounded-[6px] bg-primary text-on-primary text-[13px] font-medium hover:opacity-90 disabled:opacity-40 disabled:cursor-not-allowed transition-opacity duration-fast ease-out focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-accent"
          >
            <span>{{ isFirstTimeSetup ? 'Tạo Vault' : 'Mở khóa Vault' }}</span>
            <kbd class="font-mono text-[10px] font-medium px-1.5 py-0.5 rounded-sm bg-surface/30 text-on-primary">Enter</kbd>
          </button>
        </div>
      </form>
    </div>

    <footer class="h-8 shrink-0 px-4 border-t border-outline-subtle bg-surface-elevated/60 flex items-center justify-between text-[12px] text-on-surface-muted">
      <span>SnapKey · Windows 11</span>
      <div class="flex items-center gap-3">
        <span class="inline-flex items-center gap-1">
          <kbd class="font-mono text-[10px] font-medium px-1 py-0.5 rounded-sm bg-surface-subtle border border-outline text-on-surface-subtle">Enter</kbd>
          <span>Xác nhận</span>
        </span>
        <span class="inline-flex items-center gap-1">
          <kbd class="font-mono text-[10px] font-medium px-1 py-0.5 rounded-sm bg-surface-subtle border border-outline text-on-surface-subtle">Esc</kbd>
          <span>Ẩn cửa sổ</span>
        </span>
      </div>
    </footer>
  </div>
</template>
