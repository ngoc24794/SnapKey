import Fuse from 'fuse.js';
import { computed, type ComputedRef, type Ref } from 'vue';
import type { SecretSummary } from '../types';

interface SearchableSecret {
  item: SecretSummary;
  normalizedTitle: string;
  normalizedTags: string[];
  words: string[];
}

export interface HighlightSegment {
  text: string;
  match: boolean;
}

export function normalizeText(value: string): string {
  return value
    .normalize('NFD')
    .replace(/[\u0300-\u036f]/g, '')
    .replace(/đ/g, 'd')
    .replace(/Đ/g, 'D')
    .toLowerCase();
}

export function highlightTitle(title: string, query: string): HighlightSegment[] {
  const normalizedQuery = normalizeText(query).trim();
  if (!normalizedQuery) {
    return [{ text: title, match: false }];
  }

  const tokens = Array.from(new Set(normalizedQuery.split(/\s+/).filter(Boolean)));
  if (tokens.length === 0) {
    return [{ text: title, match: false }];
  }

  let normalized = '';
  const origStartMap: number[] = [];
  const origEndMap: number[] = [];

  for (let i = 0; i < title.length; i++) {
    const ch = title[i];
    const normCh = normalizeText(ch);
    for (let j = 0; j < normCh.length; j++) {
      normalized += normCh[j];
      origStartMap.push(i);
      origEndMap.push(i + 1);
    }
  }

  const matchedChars = new Array<boolean>(title.length).fill(false);
  let hasAnyMatch = false;

  for (const token of tokens) {
    let searchFrom = 0;
    while (searchFrom < normalized.length) {
      const idx = normalized.indexOf(token, searchFrom);
      if (idx === -1) {
        break;
      }
      const startOrig = origStartMap[idx];
      const endOrig = origEndMap[idx + token.length - 1];
      for (let k = startOrig; k < endOrig; k++) {
        matchedChars[k] = true;
      }
      hasAnyMatch = true;
      searchFrom = idx + token.length;
    }
  }

  if (!hasAnyMatch) {
    return [{ text: title, match: false }];
  }

  const segments: HighlightSegment[] = [];
  let currentMatch = matchedChars[0];
  let buffer = '';

  for (let i = 0; i < title.length; i++) {
    if (matchedChars[i] === currentMatch) {
      buffer += title[i];
    } else {
      segments.push({ text: buffer, match: currentMatch });
      currentMatch = matchedChars[i];
      buffer = title[i];
    }
  }
  if (buffer) {
    segments.push({ text: buffer, match: currentMatch });
  }

  return segments;
}

function isWordSubsequence(token: string, word: string): boolean {
  if (token.length < 2 || word.length < token.length || word[0] !== token[0]) {
    return false;
  }
  let tokenIdx = 0;
  for (let i = 0; i < word.length && tokenIdx < token.length; i++) {
    if (word[i] === token[tokenIdx]) {
      tokenIdx++;
    }
  }
  return tokenIdx === token.length;
}

export function searchSecrets(
  items: SecretSummary[],
  query: string,
  fuseInstance?: Fuse<SearchableSecret>,
  searchableItems?: SearchableSecret[],
): SecretSummary[] {
  const normalizedQuery = normalizeText(query).trim();
  if (!normalizedQuery) {
    return items;
  }

  const tokens = normalizedQuery.split(/\s+/).filter(Boolean);
  if (tokens.length === 0) {
    return items;
  }

  const prepared =
    searchableItems ??
    items.map((item) => {
      const normalizedTitle = normalizeText(item.title);
      const normalizedTags = item.tags.map(normalizeText);
      const words = [
        ...normalizedTitle.split(/[^a-z0-9]+/).filter(Boolean),
        ...normalizedTags.flatMap((t) => t.split(/[^a-z0-9]+/).filter(Boolean)),
      ];
      return {
        item,
        normalizedTitle,
        normalizedTags,
        words,
      };
    });

  const fuse =
    fuseInstance ??
    new Fuse(prepared, {
      keys: [
        { name: 'normalizedTitle', weight: 0.65 },
        { name: 'normalizedTags', weight: 0.35 },
      ],
      includeScore: true,
      ignoreLocation: true,
      threshold: 0.45,
      minMatchCharLength: 1,
    });

  const scoresById = new Map<string, { matched: number; totalScore: number }>();

  for (const token of tokens) {
    const tokenScores = new Map<string, number>();

    for (const result of fuse.search(token)) {
      const id = result.item.item.id;
      const score = result.score ?? 0.5;
      const prev = tokenScores.get(id);
      if (prev === undefined || score < prev) {
        tokenScores.set(id, score);
      }
    }

    for (const entry of prepared) {
      const id = entry.item.id;
      if (
        entry.normalizedTitle.includes(token) ||
        entry.normalizedTags.some((tag) => tag.includes(token))
      ) {
        const prev = tokenScores.get(id);
        if (prev === undefined || 0.05 < prev) {
          tokenScores.set(id, 0.05);
        }
        continue;
      }

      if (entry.words.some((word) => isWordSubsequence(token, word))) {
        const prev = tokenScores.get(id);
        if (prev === undefined || 0.3 < prev) {
          tokenScores.set(id, 0.3);
        }
      }
    }

    for (const [id, score] of tokenScores) {
      const current = scoresById.get(id) ?? { matched: 0, totalScore: 0 };
      current.matched += 1;
      current.totalScore += score;
      scoresById.set(id, current);
    }
  }

  const itemById = new Map(items.map((item) => [item.id, item]));
  const ranked = Array.from(scoresById.entries())
    .sort((a, b) => {
      if (b[1].matched !== a[1].matched) {
        return b[1].matched - a[1].matched;
      }
      return a[1].totalScore / a[1].matched - b[1].totalScore / b[1].matched;
    })
    .map(([id]) => itemById.get(id))
    .filter((item): item is SecretSummary => item !== undefined);

  return ranked;
}

export function useFuzzySearch(
  items: Ref<SecretSummary[]>,
  query: Ref<string>,
): { results: ComputedRef<SecretSummary[]> } {
  const searchable = computed<SearchableSecret[]>(() =>
    items.value.map((item) => {
      const normalizedTitle = normalizeText(item.title);
      const normalizedTags = item.tags.map(normalizeText);
      const words = [
        ...normalizedTitle.split(/[^a-z0-9]+/).filter(Boolean),
        ...normalizedTags.flatMap((t) => t.split(/[^a-z0-9]+/).filter(Boolean)),
      ];
      return {
        item,
        normalizedTitle,
        normalizedTags,
        words,
      };
    }),
  );

  const fuse = computed(
    () =>
      new Fuse(searchable.value, {
        keys: [
          { name: 'normalizedTitle', weight: 0.65 },
          { name: 'normalizedTags', weight: 0.35 },
        ],
        includeScore: true,
        ignoreLocation: true,
        threshold: 0.45,
        minMatchCharLength: 1,
      }),
  );

  const results = computed(() =>
    searchSecrets(items.value, query.value, fuse.value, searchable.value),
  );

  return { results };
}
