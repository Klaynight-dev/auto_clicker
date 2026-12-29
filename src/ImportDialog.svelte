<!-- Export et import de profils et de macros. Rien d'importé n'est ajouté sans avoir montré ce que ça fera. -->
<script module lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { FILE_VERSION, freeName, parseImport, type Profile } from './settings';
  import type { Act, Macro } from './macros';
  import { S, ui } from './state.svelte';
  import { tr } from './i18n.svelte';

  const dlg = $state({ open: false, data: null as ReturnType<typeof parseImport> | null });

  export async function exportFile(content: { profiles?: Profile[]; macros?: Macro[] }, name: string) {
    try {
      const data = JSON.stringify({ autoClicker: FILE_VERSION, ...content }, null, 2);
      await invoke('export_json', { data, name: name.replace(/[\\/:*?"<>|]/g, '_') });
    } catch (e) { ui.notice = tr('Export impossible : {0}', reason(String(e))); }
  }
  const reason = (e: string) => (e === 'too_big' ? tr('fichier trop gros (5 Mo max)') : e === 'bad_json' ? tr('ce n’est pas un fichier JSON') : e);

  export async function importFile() {
    ui.notice = '';
    let text: string | null;
    try { text = await invoke<string | null>('import_json'); } catch (e) { ui.notice = tr('Import impossible : {0}', reason(String(e))); return; }
    if (text === null) return;
    try { dlg.data = parseImport(text); dlg.open = true; } catch { ui.notice = tr('Import refusé : ce fichier n’est pas un export valide.'); }
  }

  function add() {
    const d = dlg.data;
    if (!d || ui.running || ui.recording) return;
    for (const p of d.profiles) {
      // Une application déjà liée à un de vos profils le reste.
      const apps = p.apps!.filter((a) => !S.profiles.some((x) => x.apps?.includes(a)));
      S.profiles.push({ ...p, apps, name: freeName(p.name, S.profiles.map((x) => x.name)) });
    }
    S.macros.push(...d.macros);
    if (d.macros.length) S.sel = d.macros[0].id;
    dlg.open = false;
    ui.notice = tr('Import terminé.');
  }

  // Les retours à la ligne et les caractères invisibles sont montrés : ils changent ce qui sera tapé.
  const show = (s: string) => JSON.stringify(s).replace(/\p{Cf}|[\u2028\u2029]/gu, (c) => '\\u' + c.codePointAt(0)!.toString(16));
  const describe = (a: Act) =>
    a.type === 'launch' ? tr('Lance {0}', show(a.path))
    : a.type === 'text' ? tr('Écrit {0}', show(a.text)) + (a.enter ? ' + ' + tr('Entrée') : '')
    : a.type === 'key' ? tr('Touche {0}', a.combo || '—')
    : a.type === 'wait' ? tr('Attend {0} ms', a.ms)
    : a.type === 'drag' ? `${tr('Glisser')} ${a.x}, ${a.y} → ${a.x2}, ${a.y2}`
    : a.type === 'scroll' ? `${tr('Molette')} ${a.dy} / ${a.dx} (${a.x}, ${a.y})`
    : a.type === 'waitcolor' ? `${tr('Attendre une couleur')} ${a.color} (${a.x}, ${a.y})`
    : `${tr(a.type === 'click' ? 'Clic' : 'Déplacer')} ${a.x}, ${a.y}${a.type === 'click' ? ' · ' + a.button : ''}`;
  const risky = (a: Act) => a.type === 'launch' || a.type === 'text' || a.type === 'key';
</script>

<script lang="ts">
  import { Modal, Button } from '@kotbo/ui';
  const macros = $derived([
    ...(dlg.data?.macros ?? []).map((m) => ({ m, from: '' })),
    ...(dlg.data?.profiles ?? []).flatMap((p) => p.macros.map((m) => ({ m, from: p.name }))),
  ]);
</script>

<Modal bind:open={dlg.open} title={tr('Vérifier avant d’importer')} size="md">
  <div class="imp">
    <p class="warn">{tr('Une macro peut lancer des programmes et taper du texte. N’importez que des fichiers dont vous connaissez l’origine.')}</p>
    <p class="hint">{tr('Les touches de raccourci du fichier ne sont pas reprises.')}</p>
    {#each dlg.data?.profiles ?? [] as p}
      <p><b>{tr('Profil « {0} »', p.name)}</b>{#if p.apps?.length} · {tr('s’active avec {0}', p.apps.join(', '))}{/if}</p>
    {/each}
    {#each macros as { m, from }}
      <h4>{m.name || tr('Sans nom')}{#if from} <small>({from})</small>{/if}</h4>
      <ol>{#each m.steps as a}<li class:risky={risky(a)}>{describe(a)}</li>{/each}</ol>
    {/each}
  </div>
  {#snippet footer()}
    <div class="impbtns">
      <Button variant="secondary" onclick={() => (dlg.open = false)}>{tr('Annuler')}</Button>
      <Button onclick={add} disabled={ui.running || ui.recording}>{tr('Ajouter')}</Button>
    </div>
  {/snippet}
</Modal>
