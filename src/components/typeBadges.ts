import type { SecretType } from '../types';

export const SECRET_TYPE_OPTIONS: Array<{
  value: SecretType;
  label: string;
  badgeClass: string;
}> = [
  {
    value: 'password',
    label: 'Password',
    badgeClass: 'bg-emerald-500/15 text-emerald-300 border-emerald-500/30',
  },
  {
    value: 'connection_string',
    label: 'Conn String',
    badgeClass: 'bg-sky-500/15 text-sky-300 border-sky-500/30',
  },
  {
    value: 'env',
    label: 'ENV',
    badgeClass: 'bg-amber-500/15 text-amber-300 border-amber-500/30',
  },
  {
    value: 'note',
    label: 'Note',
    badgeClass: 'bg-violet-500/15 text-violet-300 border-violet-500/30',
  },
];

const TYPE_MAP = new Map(SECRET_TYPE_OPTIONS.map((opt) => [opt.value, opt]));

export function getSecretTypeMeta(type: SecretType): {
  label: string;
  badgeClass: string;
} {
  return (
    TYPE_MAP.get(type) ?? {
      label: type,
      badgeClass: 'bg-slate-500/15 text-slate-300 border-slate-500/30',
    }
  );
}
