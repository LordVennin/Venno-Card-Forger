<script lang="ts">
  import { tick } from "svelte";
  import Dialog from "../ui/Dialog.svelte";
  import { card } from "../state/card.svelte";
  import { ed } from "../state/editor.svelte";
  import CardForm from "./CardForm.svelte";
  import CreditLines from "./CreditLines.svelte";

  // All of the card's text in one place: for what is not typed on the card (a layout's own text,
  // rules with their reminder text taken out), or to see it whole. Symbols are typed in braces.
  let box = $state<HTMLElement>();

  // A field the canvas asked for (a double-click on text that is not typed on the card) gets the cursor.
  $effect(() => {
    const want = ed.focusField;
    if (!want || !box) return;
    ed.focusField = null;
    void tick().then(() => {
      const field = box?.querySelector<HTMLInputElement | HTMLTextAreaElement>(`[data-field="${want}"]`);
      field?.scrollIntoView({ block: "center" });
      field?.focus();
      field?.select();
    });
  });
</script>

<Dialog label="The card's text" width="min(560px, 92vw)" onclose={() => (card.showText = false)}>
  <div class="text" bind:this={box}>
    <h3>{card.side?.name ?? "The card"}'s text</h3>
    <p class="note">Most of it can be typed straight on the card: double-click the words there. Symbols are typed in braces: {"{T}"}, {"{G}"}, {"{2}{U}"}.</p>
    <CardForm />
    {#if card.creditLines.length}<h4>Credit lines</h4><CreditLines />{/if}
    <div class="end"><button onclick={() => (card.showText = false)}>Done</button></div>
  </div>
</Dialog>

<style>
  .text { display: flex; flex-direction: column; gap: 8px; overflow: auto; }
  h3, h4 { margin: 0; }
  .end { display: flex; justify-content: flex-end; }
</style>
