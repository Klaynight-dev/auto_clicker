// CHANGELOG.md est la source unique : cette liste alimente la fenêtre « Nouveautés » (plus récent en premier).
import raw from '../CHANGELOG.md?raw';

export const versions = raw.split(/^## /m).slice(1).map((b) => {
  const [head, ...lines] = b.trim().split('\n');
  const [v, date] = head.split(' · ');
  return { v: v.trim(), date: date?.trim() ?? '', items: lines.filter((l) => l.startsWith('- ')).map((l) => l.slice(2)) };
});
