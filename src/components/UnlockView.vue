<script setup lang="ts">
import { nextTick, onMounted, ref, watch } from 'vue';

const props = defineProps<{
  initialized: boolean;
  loading: boolean;
  error: string | null;
}>();

const emit = defineEmits<{
  submit: [password: string];
  hide: [];
}>();

const password = ref('');
const confirmPassword = ref('');
const localError = ref<string | null>(null);
const passwordInput = ref<HTMLInputElement | null>(null);

function focusInput(): void {
  nextTick(() => {
    passwordInput.value?.focus();
    passwordInput.value?.select();
  });
}

function handleSubmit(): void {
  localError.value = null;
  if (!password.value) {
    localError.value = 'Master password is required.';
    focusInput();
    return;
  }
  if (!props.initialized && password.value !== confirmPassword.value) {
    localError.value = 'Passwords do not match.';
    return;
  }
  emit('submit', password.value);
}

function handleKeydown(event: KeyboardEvent): void {
  if (event.key === 'Escape') {
    event.preventDefault();
    emit('hide');
  }
}

watch(
  () => props.initialized,
  () => {
    password.value = '';
    confirmPassword.value = '';
    localError.value = null;
    focusInput();
  },
);

onMounted(() => {
  focusInput();
});

defineExpose({ focusInput });
</script>

<template>
  <div class="flex h-full flex-col justify-between" @keydown="handleKeydown">
    <div class="flex items-center justify-between border-b border-slate-800/80 px-5 py-3.5">
      <div class="flex items-center gap-2.5">
        <div
          class="flex h-7 w-7 items-center justify-center rounded-lg border border-sky-500/30 bg-sky-500/10 text-sky-400"
        >
          <svg class="h-4 w-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
            <rect x="3" y="11" width="18" height="11" rx="2" />
            <path d="M7 11V7a5 5 0 0 1 10 0v4" />
          </svg>
        </div>
        <div>
          <h1 class="text-sm font-semibold tracking-tight text-slate-100">SnapKey</h1>
          <p class="text-[11px] text-slate-400">
            {{ initialized ? 'Vault Locked' : 'First-Launch Vault Setup' }}
          </p>
        </div>
      </div>
      <span
        class="rounded-md border border-slate-700/80 bg-slate-900/80 px-2 py-0.5 text-[10px] font-medium uppercase tracking-wider text-slate-400"
      >
        {{ initialized ? 'Unlock' : 'Initialize' }}
      </span>
    </div>

    <form class="flex flex-1 flex-col justify-center px-8" @submit.prevent="handleSubmit">
      <div class="mx-auto w-full max-w-md space-y-3.5">
        <div>
          <label class="mb-1.5 block text-xs font-medium text-slate-300">
            {{ initialized ? 'Master Password' : 'Create Master Password' }}
          </label>
          <input
            ref="passwordInput"
            v-model="password"
            type="password"
            autocomplete="off"
            placeholder="Enter master password..."
            :disabled="loading"
            class="w-full rounded-xl border border-slate-700/80 bg-slate-900/90 px-3.5 py-2.5 text-sm text-slate-100 placeholder-slate-500 outline-none transition focus:border-sky-400/70 focus:ring-2 focus:ring-sky-500/20 disabled:opacity-60"
          />
        </div>

        <div v-if="!initialized">
          <label class="mb-1.5 block text-xs font-medium text-slate-300">
            Confirm Master Password
          </label>
          <input
            v-model="confirmPassword"
            type="password"
            autocomplete="off"
            placeholder="Re-enter master password..."
            :disabled="loading"
            class="w-full rounded-xl border border-slate-700/80 bg-slate-900/90 px-3.5 py-2.5 text-sm text-slate-100 placeholder-slate-500 outline-none transition focus:border-sky-400/70 focus:ring-2 focus:ring-sky-500/20 disabled:opacity-60"
          />
        </div>

        <p v-if="localError || error" class="text-xs font-medium text-rose-400">
          {{ localError || error }}
        </p>

        <button
          type="submit"
          :disabled="loading"
          class="flex w-full items-center justify-center rounded-xl bg-sky-500 px-4 py-2.5 text-sm font-medium text-slate-950 transition hover:bg-sky-400 focus:outline-none focus:ring-2 focus:ring-sky-400/40 disabled:cursor-not-allowed disabled:opacity-60"
        >
          {{
            loading
              ? initialized
                ? 'Unlocking...'
                : 'Creating Vault...'
              : initialized
                ? 'Unlock Vault'
                : 'Create & Unlock Vault'
          }}
        </button>
      </div>
    </form>

    <div
      class="flex items-center justify-between border-t border-slate-800/80 bg-slate-950/60 px-5 py-2 text-[11px] text-slate-400"
    >
      <span>AES-256-GCM · Argon2id</span>
      <div class="flex items-center gap-3">
        <span><kbd class="rounded bg-slate-800 px-1.5 py-0.5 text-[10px] text-slate-300">↵</kbd> Submit</span>
        <span><kbd class="rounded bg-slate-800 px-1.5 py-0.5 text-[10px] text-slate-300">Esc</kbd> Hide</span>
      </div>
    </div>
  </div>
</template>
