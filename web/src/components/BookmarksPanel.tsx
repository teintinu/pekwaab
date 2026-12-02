import { Bookmark as BookmarkIcon, MapPin, Trash2 } from 'lucide-react';
import type { Bookmark } from '../api';
import { useI18n } from '../i18n/useI18n';
import { Panel } from './ui';

interface BookmarksPanelProps {
  bookmarks: readonly Bookmark[];
  latest: { lat: number; lon: number } | null;
  syncError: boolean;
  onSave: (point: { lat: number; lon: number }) => void;
  onRemove: (id: string) => void;
  onFocus: (bookmark: Bookmark) => void;
}

export function BookmarksPanel({
  bookmarks,
  latest,
  syncError,
  onSave,
  onRemove,
  onFocus,
}: BookmarksPanelProps) {
  const { t } = useI18n();
  return (
    <Panel title={t('bookmarks.title')} icon={BookmarkIcon}>
      <button
        type="button"
        onClick={() => latest !== null && onSave(latest)}
        disabled={latest === null}
        className="mb-2 flex w-full items-center justify-center gap-1.5 rounded-lg border border-emerald-600 px-2 py-1.5 text-xs font-semibold text-emerald-700 transition hover:bg-emerald-50 disabled:cursor-not-allowed disabled:opacity-50 dark:border-emerald-500 dark:text-emerald-300 dark:hover:bg-emerald-500/10"
      >
        <MapPin className="size-3.5" aria-hidden="true" />
        {latest === null ? t('bookmarks.needFix') : t('bookmarks.save')}
      </button>
      {syncError ? (
        <p className="mb-2 text-[11px] text-amber-700 dark:text-amber-400">
          {t('bookmarks.syncError')}
        </p>
      ) : null}
      {bookmarks.length === 0 ? (
        <p className="text-xs text-slate-500 dark:text-slate-400">{t('bookmarks.empty')}</p>
      ) : (
        <ul className="space-y-1">
          {bookmarks.map((bookmark) => (
            <li key={bookmark.id} className="flex items-center gap-1">
              <button
                type="button"
                onClick={() => onFocus(bookmark)}
                className="flex min-w-0 flex-1 items-center gap-2 rounded-lg px-1.5 py-1 text-left hover:bg-slate-100 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-emerald-600 dark:hover:bg-slate-800"
                title={`${bookmark.lat.toFixed(5)}, ${bookmark.lon.toFixed(5)}`}
              >
                <BookmarkIcon className="size-3.5 shrink-0 text-emerald-600 dark:text-emerald-400" aria-hidden="true" />
                <span className="min-w-0 flex-1">
                  <span className="block truncate text-sm text-slate-800 dark:text-slate-100">
                    {bookmark.name}
                  </span>
                  <span className="block text-[10px] text-slate-500 dark:text-slate-400">
                    {new Date(bookmark.created_at_ms).toLocaleDateString()}
                  </span>
                </span>
              </button>
              <button
                type="button"
                onClick={() => onRemove(bookmark.id)}
                aria-label={t('bookmarks.delete', { name: bookmark.name })}
                className="rounded-full p-1.5 text-slate-400 hover:bg-rose-50 hover:text-rose-600 dark:hover:bg-rose-500/10"
              >
                <Trash2 className="size-3.5" aria-hidden="true" />
              </button>
            </li>
          ))}
        </ul>
      )}
    </Panel>
  );
}
