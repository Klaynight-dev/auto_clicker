// Images de fond gardées par Rust, désignées par leur nom de fichier ; lues une fois puis servies en URL blob.
import { invoke } from '@tauri-apps/api/core';

const urls = new Map<string, Promise<string>>();

export function bgUrl(name: string) {
  if (name.startsWith('data:')) return Promise.resolve(name);
  let url = urls.get(name);
  if (!url) {
    url = invoke<ArrayBuffer>('bg_read', { name }).then((bytes) => URL.createObjectURL(new Blob([bytes])));
    url.catch(() => urls.delete(name));
    urls.set(name, url);
  }
  return url;
}

export function bgForget(name: string) {
  urls.get(name)?.then(URL.revokeObjectURL, () => {});
  urls.delete(name);
  if (!name.startsWith('data:')) invoke('bg_remove', { name }).catch(() => {});
}
