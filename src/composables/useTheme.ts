import { onMounted, onUnmounted, ref } from 'vue';
import type { ThemeMode } from '../types';

const currentMode = ref<ThemeMode>('dark');
let mediaQuery: MediaQueryList | null = null;
let initialized = false;

function resolveTheme(mode: ThemeMode): 'dark' | 'light' {
  if (mode === 'system') {
    return window.matchMedia('(prefers-color-scheme: light)').matches ? 'light' : 'dark';
  }
  return mode;
}

export function applyTheme(mode: ThemeMode): void {
  currentMode.value = mode;
  const resolved = resolveTheme(mode);
  if (resolved === 'light') {
    document.documentElement.setAttribute('data-theme', 'light');
  } else {
    document.documentElement.removeAttribute('data-theme');
  }
}

function handleSystemChange(): void {
  if (currentMode.value === 'system') {
    applyTheme('system');
  }
}

export function useTheme() {
  onMounted(() => {
    if (!initialized && typeof window !== 'undefined') {
      mediaQuery = window.matchMedia('(prefers-color-scheme: light)');
      mediaQuery.addEventListener('change', handleSystemChange);
      initialized = true;
    }
  });

  onUnmounted(() => {
    if (mediaQuery && initialized) {
      mediaQuery.removeEventListener('change', handleSystemChange);
      initialized = false;
    }
  });

  return {
    themeMode: currentMode,
    applyTheme,
  };
}
