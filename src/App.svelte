<script>
  import { invoke } from "@tauri-apps/api/core";
  import { open } from "@tauri-apps/plugin-dialog";
  import Sidebar from "./Sidebar.svelte";
  import Editor from "./Editor.svelte";

  let files = [];
  let selectedFile = null;
  let content = "";
  let notesDir = "";
  let hasUnsavedChanges = false;
  let searchKeyword = "";
  let searchResults = [];
  let isSearching = false;
  let allTags = [];
  let selectedTag = null;
  let sidebarView = "files";

  async function selectDirectory() {
    const selected = await open({
      directory: true,
      multiple: false,
      title: "选择笔记文件夹",
    });

    if (selected) {
      notesDir = selected;
      await loadFiles();
    }
  }

  async function loadFiles() {
    try {
      files = await invoke("list_markdown_files", { dirPath: notesDir });
      await loadTags();
    } catch (error) {
      console.error("加载文件失败:", error);
    }
  }

  async function loadTags() {
    if (!notesDir) return;
    try {
      allTags = await invoke("get_all_tags", { dirPath: notesDir });
    } catch (error) {
      console.error("加载标签失败:", error);
    }
  }

  function selectTag(tag) {
    if (selectedTag === tag) {
      selectedTag = null;
    } else {
      selectedTag = tag;
    }
    sidebarView = "files";
  }

  function setSidebarView(view) {
    sidebarView = view;
  }

  $: filteredFiles = selectedTag
    ? files.filter((f) => f.tags.includes(selectedTag))
    : files;

  async function selectFile(file) {
    if (hasUnsavedChanges && selectedFile) {
      const confirmed = confirm("当前文件有未保存的更改，确定要切换吗？");
      if (!confirmed) return;
    }

    selectedFile = file;
    try {
      content = await invoke("read_file_content", { filePath: file.path });
      hasUnsavedChanges = false;
    } catch (error) {
      console.error("读取文件失败:", error);
    }
  }

  async function saveFile() {
    if (!selectedFile) return;

    try {
      await invoke("save_file_content", {
        filePath: selectedFile.path,
        content,
      });
      hasUnsavedChanges = false;
    } catch (error) {
      console.error("保存文件失败:", error);
    }
  }

  function handleContentChange(newContent) {
    content = newContent;
    hasUnsavedChanges = true;
  }

  async function searchFiles(keyword) {
    searchKeyword = keyword;
    searchResults = [];

    if (!keyword.trim() || !notesDir) {
      return;
    }

    isSearching = true;
    try {
      const result = await invoke("search_in_files", {
        dirPath: notesDir,
        keyword: keyword.trim(),
      });
      searchResults = result.matches;
    } catch (error) {
      console.error("搜索失败:", error);
    } finally {
      isSearching = false;
    }
  }

  async function selectSearchResult(match) {
    const file = files.find((f) => f.path === match.file_path);
    if (file) {
      await selectFile(file);
    }
  }

  function clearSearch() {
    searchKeyword = "";
    searchResults = [];
  }

  function handleKeydown(e) {
    if ((e.ctrlKey || e.metaKey) && e.key === "s") {
      e.preventDefault();
      saveFile();
    }
  }
</script>

<svelte:window on:keydown={handleKeydown} />

<div class="app">
  <Sidebar
    files={filteredFiles}
    {selectedFile}
    {notesDir}
    {searchKeyword}
    {searchResults}
    {isSearching}
    {allTags}
    {selectedTag}
    {sidebarView}
    on:select-file={(e) => selectFile(e.detail)}
    on:select-directory={selectDirectory}
    on:refresh={loadFiles}
    on:search={(e) => searchFiles(e.detail)}
    on:clear-search={clearSearch}
    on:select-search-result={(e) => selectSearchResult(e.detail)}
    on:select-tag={(e) => selectTag(e.detail)}
    on:set-view={(e) => setSidebarView(e.detail)}
  />
  <Editor
    {content}
    {selectedFile}
    {hasUnsavedChanges}
    on:content-change={(e) => handleContentChange(e.detail)}
    on:save={saveFile}
  />
</div>

<style>
  .app {
    display: flex;
    width: 100vw;
    height: 100vh;
    overflow: hidden;
  }
</style>
