<script>
  import { onMount, createEventDispatcher, afterUpdate } from "svelte";
  import CodeMirror from "codemirror";
  import "codemirror/lib/codemirror.css";
  import "codemirror/theme/material-darker.css";
  import "codemirror/mode/markdown/markdown";

  export let content = "";
  export let selectedFile = null;
  export let hasUnsavedChanges = false;

  const dispatch = createEventDispatcher();

  let editorContainer;
  let editor;

  onMount(() => {
    editor = CodeMirror(editorContainer, {
      value: content,
      mode: "markdown",
      theme: "material-darker",
      lineNumbers: true,
      lineWrapping: true,
      indentUnit: 2,
      tabSize: 2,
      indentWithTabs: false,
      autofocus: false,
    });

    editor.on("change", () => {
      const newContent = editor.getValue();
      dispatch("content-change", newContent);
    });
  });

  afterUpdate(() => {
    if (editor && editor.getValue() !== content) {
      const cursor = editor.getCursor();
      editor.setValue(content);
      editor.setCursor(cursor);
    }
  });

  function saveFile() {
    dispatch("save");
  }
</script>

<div class="editor-container">
  <div class="editor-header">
    {#if selectedFile}
      <div class="file-info">
        <span class="file-title">{selectedFile.name}</span>
        {#if hasUnsavedChanges}
          <span class="unsaved-badge">● 未保存</span>
        {/if}
      </div>
      <button class="save-btn" on:click={saveFile} disabled={!hasUnsavedChanges}>
        💾 保存 (Ctrl+S)
      </button>
    {:else}
      <div class="placeholder-text">选择一个文件开始编辑</div>
    {/if}
  </div>
  <div class="editor-wrapper" bind:this={editorContainer}></div>
</div>

<style>
  .editor-container {
    flex: 1;
    display: flex;
    flex-direction: column;
    background: #1e1e2e;
    min-width: 0;
  }

  .editor-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 12px 20px;
    background: #181825;
    border-bottom: 1px solid #313244;
  }

  .file-info {
    display: flex;
    align-items: center;
    gap: 12px;
  }

  .file-title {
    font-size: 16px;
    font-weight: 600;
    color: #cdd6f4;
  }

  .unsaved-badge {
    font-size: 12px;
    color: #fab387;
    font-weight: 500;
  }

  .save-btn {
    padding: 8px 16px;
    background: #a6e3a1;
    color: #1e1e2e;
    border: none;
    border-radius: 6px;
    cursor: pointer;
    font-size: 14px;
    font-weight: 500;
    transition: all 0.2s;
  }

  .save-btn:hover:not(:disabled) {
    background: #94e2d5;
  }

  .save-btn:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }

  .placeholder-text {
    color: #6c7086;
    font-size: 14px;
  }

  .editor-wrapper {
    flex: 1;
    overflow: hidden;
  }

  .editor-wrapper :global(.CodeMirror) {
    height: 100%;
    font-family: "JetBrains Mono", "Fira Code", Consolas, monospace;
    font-size: 14px;
  }

  .editor-wrapper :global(.CodeMirror-gutters) {
    background: #1e1e2e;
    border-right: 1px solid #313244;
  }

  .editor-wrapper :global(.CodeMirror-linenumber) {
    color: #6c7086;
  }
</style>
