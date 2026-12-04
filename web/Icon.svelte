<script lang="ts">
 import {paths,type IconName} from './icons';
 // Sizes are limited on purpose: 16 default, 14 in dense chrome, 12 for micro marks.
 export let name:IconName;
 export let size=16;
</script>
<svg class="icon" viewBox="0 0 24 24" width={size} height={size} aria-hidden="true" focusable="false"><path d={paths[name]}/></svg>
<style>
 .icon{display:block;flex:none;fill:none;stroke:currentColor;stroke-width:1.6;stroke-linecap:round;stroke-linejoin:round}
</style>
