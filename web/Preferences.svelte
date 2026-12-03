<script lang="ts">
import About from './About.svelte';
export let section='Appearance';
export let layout:'side'|'top'='side';
export let background='wallpaper';
export let wallpaper='';
export let profileName='';
export let avatar='';
export let banner='';
export let engine='google';
export let density='comfortable';
export let toolbar='standard';
export let accent='ice';
export let importPins:()=>void;
export let dismiss:()=>void;
export let updateImage:(event:Event,kind:'wallpaper'|'avatar'|'banner'|'shortcut')=>void;
export let pinCount=0;
const sections=[{name:'Appearance',icon:'appearance'},{name:'Shortcuts',icon:'grid'},{name:'Search',icon:'search'},{name:'Profile',icon:'profile'},{name:'About',icon:'info'}];
const variations=[{key:'wallpaper',title:'Default wallpaper',hint:'Courtyard photo'},{key:'custom',title:'Custom image',hint:'Choose a photo from your computer.'},{key:'plain',title:'Plain',hint:'Solid dark background'}];
</script>
<section class="preferences" aria-label="Drift settings">
  <nav aria-label="Settings sections" class="pref-nav">
    <button class="pref-back" on:click={dismiss} aria-label="Close settings"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="m14 6-6 6 6 6"/></svg><span>Back</span></button>
    {#each sections as item}
      <button class:selected={section===item.name} aria-label={item.name} aria-current={section===item.name?'page':undefined} on:click={()=>section=item.name}>
        <svg viewBox="0 0 24 24" aria-hidden="true">
          {#if item.icon==='appearance'}<rect x="4" y="5" width="16" height="14" rx="2"/><path d="m4 15 5-5 4 4 3-2 4 4"/>
          {:else if item.icon==='grid'}<rect x="5" y="5" width="5" height="5" rx="1"/><rect x="14" y="5" width="5" height="5" rx="1"/><rect x="5" y="14" width="5" height="5" rx="1"/><rect x="14" y="14" width="5" height="5" rx="1"/>
          {:else if item.icon==='search'}<circle cx="10.5" cy="10.5" r="5.5"/><path d="m15 15 4 4"/>
          {:else if item.icon==="info"}<circle cx="12" cy="12" r="8"/><path d="M12 12v4m0-8h.01"/>{:else}<circle cx="12" cy="9" r="3"/><path d="M6 19v-1.5a6 5 0 0 1 12 0V19"/>
          {/if}
        </svg>
        <span>{item.name}</span>
      </button>
    {/each}
  </nav>
  <div class="pref-body">
    {#if section!=='About'}<header><h1>{section}</h1></header>{/if}
    {#if section==='Appearance'}
      <h2>Background</h2>
      <div class="pref-group">
        {#each variations as v}
          <button class="option" on:click={()=>background=v.key} aria-pressed={background===v.key}>
            <span class={'sample '+v.key}>{#if v.key==='custom'&&wallpaper}<img src={wallpaper} alt="" />{/if}</span>
            <span class="option-text"><strong>{v.title}</strong><span>{v.hint}</span></span>
            <span class:checked={background===v.key} class="radio" aria-hidden="true"></span>
          </button>
        {/each}
        {#if background==='custom'}<label class="file-button">Choose background<input type="file" accept="image/png,image/jpeg,image/webp,image/gif" on:change={(e)=>updateImage(e,'wallpaper')} /></label>{/if}
      </div>
      <h2>Layout</h2>
      <div class="pref-group">
        <label class="setting-line"><span>Tabs</span><select bind:value={layout}><option value="side">Side</option><option value="top">Top</option></select></label>
        <label class="setting-line"><span>Toolbar</span><select bind:value={toolbar}><option value="standard">Standard</option><option value="minimal">Minimal</option></select></label>
        <label class="setting-line"><span>Toolbar spacing</span><select bind:value={density}><option value="comfortable">Comfortable</option><option value="compact">Compact</option></select></label>
        <label class="setting-line"><span>Accent</span><select bind:value={accent}><option value="ice">Ice blue</option><option value="sage">Sage</option><option value="sand">Sand</option></select></label>
      </div>
    {:else if section==='Shortcuts'}
      <div class="pref-group">
        <div class="setting-line"><span><strong>Saved sites</strong><small>{pinCount} {pinCount===1?'shortcut':'shortcuts'} on your new-tab page</small></span></div>
        <div class="setting-line"><span><strong>Import bookmarks</strong><small>Choose an HTML export from another browser.</small></span><button class="secondary" on:click={importPins}>Import</button></div>
      </div>
    {:else if section==='About'}
      <About />
    {:else if section==='Search'}
      <div class="pref-group"><label class="setting-line"><span><strong>Default search engine</strong><small>Used in the address bar and on new tabs.</small></span><select bind:value={engine}><option value="google">Google</option><option value="duckduckgo">DuckDuckGo</option><option value="bing">Bing</option></select></label></div>
    {:else}
      <div class="profile-card">
        <div class="banner">{#if banner}<img src={banner} alt="Profile banner"/>{/if}</div>
        <div class="profile-id"><div class="avatar">{#if avatar}<img src={avatar} alt=""/>{:else}{(profileName.trim().slice(0,1)||'D').toUpperCase()}{/if}</div><strong>{profileName.trim()||'Drift profile'}</strong></div>
      </div>
      <div class="pref-group profile-fields">
        <label class="setting-line"><span>Display name</span><input type="text" maxlength="40" placeholder="Drift profile" bind:value={profileName}/></label>
        <div class="setting-line"><span>Profile picture</span><div class="image-actions">{#if avatar}<button class="secondary" on:click={()=>avatar=''}>Reset</button>{/if}<label class="file-button">Choose image<input type="file" accept="image/png,image/jpeg,image/webp,image/gif" aria-label="Choose profile picture" on:change={(e)=>updateImage(e,'avatar')} /></label></div></div>
        <div class="setting-line"><span>Profile banner</span><div class="image-actions">{#if banner}<button class="secondary" on:click={()=>banner=''}>Reset</button>{/if}<label class="file-button">Choose image<input type="file" accept="image/png,image/jpeg,image/webp,image/gif" aria-label="Choose profile banner" on:change={(e)=>updateImage(e,'banner')} /></label></div></div>
      </div>
    {/if}
  </div>
</section>
<style>
.preferences{--settings-ink:#eceef0;--settings-muted:#a5a9af;--settings-surface:#18191b;--settings-side:#151618;--settings-divider:#2d2f33;--settings-hover:#212326;--settings-selected:#27292d;--settings-focus:#a9c9de;min-height:100%;display:grid;grid-template-columns:172px minmax(0,1fr);color:var(--settings-ink);background:var(--settings-surface);color-scheme:dark}
.pref-nav{padding:19px 10px;display:flex;align-items:stretch;flex-direction:column;gap:2px;background:var(--settings-side);border-right:1px solid var(--settings-divider)}
.pref-nav button{display:flex;align-items:center;gap:9px;min-height:34px;padding:6px 9px;text-align:left;border:0;border-radius:5px;background:transparent;color:var(--settings-muted);font-size:13px;transition:background-color 120ms ease-out,color 120ms ease-out}
.pref-nav button:hover,.option:hover{background:var(--settings-hover);color:var(--settings-ink)}
.pref-nav button.selected{background:var(--settings-selected);color:var(--settings-ink);font-weight:600}
.pref-nav .pref-back{margin-bottom:12px}
.pref-nav svg{width:16px;height:16px;flex:none;fill:none;stroke:currentColor;stroke-linecap:round;stroke-linejoin:round;stroke-width:1.6}
.pref-body{width:min(calc(100% - 64px),600px);margin:38px auto 52px;min-width:0}
.pref-body header{margin-bottom:25px}
h1{font:600 24px/1.25 'Segoe UI Variable Display','Segoe UI',sans-serif;letter-spacing:-.025em;margin:0}
h2{font-size:13px;color:var(--settings-ink);font-weight:600;margin:26px 0 7px}
.pref-group{display:flex;flex-direction:column;border-top:1px solid var(--settings-divider);border-bottom:1px solid var(--settings-divider)}
.option{display:grid;align-items:center;text-align:left;width:100%;grid-template-columns:76px minmax(0,1fr) 16px;gap:13px;border:0;background:transparent;padding:8px 9px;border-radius:0;transition:background-color 120ms ease-out}
.option+.option,.setting-line+.setting-line{border-top:1px solid var(--settings-divider)}
.option-text{display:grid;gap:3px}
.option-text strong,.setting-line strong{font-size:13px;font-weight:600;color:var(--settings-ink)}
.option-text>span,.setting-line small{display:block;color:var(--settings-muted);font-size:12px;line-height:1.4}
.sample{display:block;height:37px;border-radius:4px;overflow:hidden;background:#27292d;border:1px solid #3d4045}
.sample.wallpaper{background:#22353f url('./courtyard.png') center/cover}
.sample.custom{background:#35383d}
.sample.plain{background:#121315}
.sample img,.banner img,.avatar img{width:100%;height:100%;object-fit:cover;display:block}
.radio{display:grid;place-items:center;width:15px;height:15px;border:1px solid #737981;border-radius:50%}
.radio.checked{border-color:var(--accent,var(--settings-focus))}
.radio.checked::after{content:'';width:7px;height:7px;border-radius:50%;background:var(--accent,var(--settings-focus))}
.setting-line{display:flex;align-items:center;justify-content:space-between;gap:14px;min-height:42px;padding:7px 9px;color:var(--settings-ink);font-size:13px}
.setting-line small{margin-top:3px}
.setting-line select,.setting-line input:not([type=file]),.file-button,.secondary{height:28px;background:var(--settings-selected);color:var(--settings-ink);border:1px solid #3d4045;border-radius:5px;padding:0 8px;font:inherit;font-size:12px}
.setting-line select,.setting-line input:not([type=file]){max-width:48%}
.file-button,.secondary{position:relative;display:inline-flex;align-items:center;padding:0 10px;cursor:pointer;white-space:nowrap;transition:background-color 120ms ease-out}
.file-button:hover,.secondary:hover{background:#313439}
.pref-group>.file-button{align-self:flex-start;margin:6px 9px 10px}
.file-button input{position:absolute;opacity:0;inset:0;width:100%;cursor:pointer}
.preferences :is(button,select,input):focus-visible,.file-button:focus-within{outline:2px solid var(--settings-focus);outline-offset:2px}
.option:focus-visible{outline-offset:-3px}
.profile-card{background:#1e2023;border-radius:5px;overflow:hidden;margin-bottom:16px}
.banner{height:74px;background:#2b2d31}
.profile-id{display:flex;gap:9px;align-items:center;padding:0 12px 10px;margin-top:-16px}
.profile-id strong{margin-top:16px;font-weight:600;font-size:13px}
.avatar{display:grid;place-items:center;position:relative;width:42px;height:42px;flex:none;background:#34363a;color:var(--settings-ink);border:3px solid #1e2023;border-radius:50%;overflow:hidden;font-size:16px}
.image-actions{display:flex;gap:6px}
@media(max-width:800px){.preferences{grid-template-columns:148px minmax(0,1fr)}.pref-body{width:calc(100% - 32px);margin-top:28px}}
@media(max-width:520px){.preferences{grid-template-columns:48px minmax(0,1fr)}.pref-nav{padding:8px 4px}.pref-nav button{padding:8px 9px}.pref-nav span{display:none}.pref-body{width:calc(100% - 20px)}.option{grid-template-columns:46px minmax(0,1fr) 16px;gap:8px}.image-actions{flex-wrap:wrap;justify-content:flex-end}}
@media(prefers-reduced-motion:reduce){.pref-nav button,.option,.file-button,.secondary{transition:none}}

.preferences{--settings-ink:var(--ink,#eff0f2);--settings-muted:var(--quiet,#aaafb6);--settings-surface:var(--canvas,#17191b);--settings-side:#1c1e21;--settings-divider:#303236;--settings-hover:#232528;--settings-selected:#303338;--settings-focus:var(--accent,#a9c9de);grid-template-columns:162px minmax(0,1fr)}
.pref-nav{padding:18px 9px;border-right:0}
.pref-nav button{border-radius:8px}
.pref-body{width:min(calc(100% - 58px),560px);margin-top:35px}
.pref-body header{margin-bottom:21px}
h1{font-size:28px;letter-spacing:-.03em}
.pref-group{border-top:0}
.option{padding:8px 7px}
.sample{border-radius:7px}
.setting-line{padding-left:7px;padding-right:7px}
.setting-line select,.setting-line input:not([type=file]),.file-button,.secondary{border-radius:7px}
.profile-card{border-radius:10px}
@media(max-width:800px){.preferences{grid-template-columns:134px minmax(0,1fr)}.pref-body{width:calc(100% - 30px);margin-top:26px}}
@media(max-width:520px){.preferences{grid-template-columns:48px minmax(0,1fr)}.pref-body{width:calc(100% - 20px)}}

/* Retain native select semantics and theme the picker on supporting WebViews. */
.preferences .setting-line select{cursor:pointer;min-width:90px}
.preferences .setting-line select:focus:not(:focus-visible){outline:none}
.preferences .setting-line select:focus-visible{outline:1px solid #bfc1c4;outline-offset:2px}
@supports (appearance:base-select){
 .setting-line select,.setting-line select::picker(select){appearance:base-select}
 .setting-line select{display:inline-flex;align-items:center;justify-content:space-between;gap:10px;padding:0 9px;border-color:#414448}
 .setting-line select:open{border-color:#73777d}
 .setting-line select::picker-icon{color:#b5b7bb;font-size:11px}
 .setting-line select::picker(select){margin-top:4px;min-width:anchor-size(width);padding:4px;background:#242629;border:1px solid #484b50;border-radius:8px;color:#eff0f2;font-size:12px}
 .setting-line select option{display:flex;align-items:center;gap:8px;min-height:28px;border-radius:5px;padding:4px 7px;white-space:nowrap}
 .setting-line select option:hover,.setting-line select option:focus{background:#393c40}
 .setting-line select option:checked{background:#303236}
 .setting-line select option::checkmark{order:1;margin-left:auto;color:#d1d3d5;font-size:11px}
}
.preferences .setting-line select:focus,
.preferences .setting-line select:focus-visible,
.preferences .file-button:focus-within{outline:none;background:#383b3f}
.preferences .file-button input:focus-visible{outline:none}
@supports (appearance:base-select){
 .preferences .setting-line select:open{border-color:#414448}
 .preferences .setting-line select option:focus,
 .preferences .setting-line select option:focus-visible{outline:none;background:#414449}
}
/* Match browser chrome while retaining the existing settings layout. */
.preferences{--settings-side:var(--panel,#222427);--settings-divider:#303236;--settings-hover:var(--hover,#292c30);--settings-selected:var(--raised,#34373b)}
.pref-nav button{border-radius:6px;padding-inline:10px;gap:8px}
.pref-nav button svg{width:15px;height:15px}
.pref-group{border-bottom:0}
.setting-line select,.setting-line input:not([type=file]),.file-button,.secondary{border-radius:6px;border-color:transparent}
.sample{border-radius:5px}
.option[aria-pressed=true] .option-text strong{color:var(--settings-ink)}
.preferences .setting-line select:focus-visible,.preferences .file-button:has(input:focus-visible){outline:1px solid var(--settings-focus);outline-offset:1px}
@media(max-width:520px){.pref-nav{padding-inline:4px}.pref-nav button{padding-inline:9px}}

</style>
