<script lang="ts">
  import { commitText } from "../state/document";
  import { dpr, ed } from "../state/editor.svelte";
  import { onScreen } from "../state/view";

  // A text layer typed into where it sits on the canvas (shown while `ed.typing` is set).
  const at = $derived(ed.typing ? onScreen(ed.typing.box) : { left: 0, top: 0, width: 0, height: 0 });

  /** Put the cursor in the box as it appears, with its words selected, ready to be typed over. */
  function takeFocus(node: HTMLTextAreaElement) {
    node.focus();
    node.select();
  }
</script>

<textarea
  class="typing"
  use:takeFocus
  style:left="{at.left}px"
  style:top="{at.top}px"
  style:width="{Math.max(at.width, 160)}px"
  style:height="{Math.max(at.height, 40)}px"
  style:font-size="{Math.max(12, ((ed.typing?.size ?? 0) * ed.view.scale) / dpr())}px"
  bind:value={() => ed.typing?.text ?? "", (text) => ed.typing && (ed.typing.text = text)}
  onblur={() => commitText(true)}
  onkeydown={(e) => {
    e.stopPropagation();
    if (e.key === "Escape") commitText(false);
    else if (e.key === "Enter" && (e.ctrlKey || e.metaKey)) commitText(true);
  }}
></textarea>

<style>
  .typing { position: absolute; background: rgba(255, 255, 255, 0.92); color: #111; border: 1px solid var(--guide); border-radius: 0; padding: 2px 4px; resize: both; font-family: inherit; z-index: 2; }
</style>
