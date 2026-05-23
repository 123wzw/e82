<script>
  import { createEventDispatcher } from "svelte";

  export let files = [];
  export let selectedFile = null;
  export let notesDir = "";
  export let searchKeyword = "";
  export let searchResults = [];
  export let isSearching = false;
  export let allTags = [];
  export let selectedTag = null;
  export let sidebarView = "files";

  const dispatch = createEventDispatcher();

  let searchInput = "";
  let searchTimeout = null;

  function debouncedSearch(value) {
    if (searchTimeout) {
      clearTimeout(searchTimeout);
    }
    searchTimeout = setTimeout(() => {
      dispatch("search", value);
    }, 300);
  }

  function handleSearchInput(e) {
    searchInput = e.target.value;
    debouncedSearch(searchInput);
  }

  function clearSearch() {
    searchInput = "";
    dispatch("clear-search");
  }

  function selectFile(file) {
    dispatch("select-file", file);
  }

  function selectSearchResult(match) {
    dispatch("select-search-result", match);
  }

  function selectDirectory() {
    dispatch("select-directory");
  }

  function refresh() {
    dispatch("refresh");
  }

  function selectTag(tag) {
    dispatch("select-tag", tag.name);
  }

  function setView(view) {
    dispatch("set-view", view);
  }

  function highlightMatch(text, start, end) {
    const chars = [...text];
    const before = chars.slice(0, start).join("");
    const match = chars.slice(start, end).join("");
    const after = chars.slice(end).join("");
    return `${escapeHtml(before)}<mark class="highlight">${escapeHtml(match)}</mark>${escapeHtml(after)}`;
  }

  function escapeHtml(text) {
    const div = document.createElement("div");
    div.textContent = text;
    return div.innerHTML;
  }
</script>

<div class="sidebar">
  <div class="sidebar-header">
    <h2>📝 笔记</h2>
    <div class="actions">
      <button class="icon-btn" on:click={refresh} title="刷新">
        ↻
      </button>
      <button class="icon-btn" on:click={selectDirectory} title="选择文件夹">
        📂
      </button>
    </div>
  </div>

  {#if notesDir}
    <div class="current-dir">
      📁 {notesDir}
    </div>
  {/if}

  <div class="search-container">
    <input
      type="text"
      class="search-input"
      placeholder="🔍 搜索笔记内容..."
      bind:value={searchInput}
      on:input={handleSearchInput}
    />
    {#if searchInput}
      <button class="clear-search-btn" on:click={clearSearch}>✕</button>
    {/if}
  </div>

  {#if !searchKeyword && notesDir}
    <div class="view-tabs">
      <button
        class="tab-btn"
        class:active={sidebarView === "files"}
        on:click={() => setView("files")}
      >
        📄 文件
      </button>
      <button
        class="tab-btn"
        class:active={sidebarView === "tags"}
        on:click={() => setView("tags")}
      >
        🏷️ 标签
      </button>
    </div>
  {/if}

  {#if selectedTag && !searchKeyword}
    <div class="tag-filter">
      <span class="tag-badge active">
        {selectedTag}
        <button class="tag-close" on:click={() => selectTag({ name: null })}>✕</button>
      </span>
      <span class="tag-filter-label">已筛选</span>
    </div>
  {/if}

  {#if searchKeyword}
    <div class="search-results">
      <div class="search-header">
        <span>搜索结果</span>
        {#if isSearching}
          <span class="searching">搜索中...</span>
        {:else}
          <span class="result-count">{searchResults.length} 个匹配</span>
        {/if}
      </div>
      <div class="search-list">
        {#if searchResults.length === 0 && !isSearching}
          <div class="no-results">没有找到匹配的内容</div>
        {:else}
          {#each searchResults as match (match.file_path + match.line_number + match.match_start)}
            <div class="search-item" on:click={() => selectSearchResult(match)}>
              <div class="search-file">{match.file_name}</div>
              <div class="search-line">
                <span class="line-num">行 {match.line_number}:</span>
                {@html highlightMatch(match.line_content, match.match_start, match.match_end)}
              </div>
            </div>
          {/each}
        {/if}
      </div>
    </div>
  {:else if sidebarView === "tags"}
    <div class="tag-cloud">
      {#if allTags.length === 0}
        <div class="empty-state">
          <p>暂无标签</p>
          <p class="hint">在 Markdown 文件的 Front-matter 中添加 tags: [标签1, 标签2]</p>
        </div>
      {:else}
        {#each allTags as tag (tag.name)}
          <button
            class="tag-item"
            class:active={selectedTag === tag.name}
            on:click={() => selectTag(tag)}
            style="font-size: {Math.min(1.2, 0.8 + tag.count * 0.1)}rem;"
          >
            {tag.name}
            <span class="tag-count">({tag.count})</span>
          </button>
        {/each}
      {/if}
    </div>
  {:else}
    <div class="file-list">
      {#if files.length === 0}
        {#if notesDir}
          <div class="empty-state">
            <p>该文件夹中没有 .md 文件</p>
          </div>
        {:else}
          <div class="empty-state">
            <p>请选择一个笔记文件夹</p>
            <button class="primary-btn" on:click={selectDirectory}>
              选择文件夹
            </button>
          </div>
        {/if}
      {:else}
        {#each files as file (file.path)}
          <div
            class="file-item"
            class:active={selectedFile?.path === file.path}
            on:click={() => selectFile(file)}
          >
            <div class="file-main">
              <span class="file-icon">📄</span>
              <span class="file-name">{file.name}</span>
            </div>
            {#if file.tags.length > 0}
              <div class="file-tags">
                {#each file.tags.slice(0, 2) as tag}
                  <span class="file-tag">{tag}</span>
                {/each}
                {#if file.tags.length > 2}
                  <span class="file-tag">+{file.tags.length - 2}</span>
                {/if}
              </div>
            {/if}
          </div>
        {/each}
      {/if}
    </div>
  {/if}
</div>

<style>
  .sidebar {
    width: 280px;
    height: 100%;
    background: #1e1e2e;
    color: #cdd6f4;
    display: flex;
    flex-direction: column;
    border-right: 1px solid #313244;
  }

  .search-container {
    position: relative;
    padding: 12px;
    border-bottom: 1px solid #313244;
  }

  .search-input {
    width: 100%;
    padding: 8px 32px 8px 12px;
    background: #313244;
    border: 1px solid #45475a;
    border-radius: 6px;
    color: #cdd6f4;
    font-size: 14px;
    outline: none;
    transition: border-color 0.2s;
  }

  .search-input:focus {
    border-color: #89b4fa;
  }

  .search-input::placeholder {
    color: #6c7086;
  }

  .clear-search-btn {
    position: absolute;
    right: 20px;
    top: 50%;
    transform: translateY(-50%);
    width: 20px;
    height: 20px;
    border: none;
    background: transparent;
    color: #6c7086;
    cursor: pointer;
    font-size: 14px;
    display: flex;
    align-items: center;
    justify-content: center;
    border-radius: 4px;
  }

  .clear-search-btn:hover {
    background: #45475a;
    color: #cdd6f4;
  }

  .search-results {
    flex: 1;
    display: flex;
    flex-direction: column;
    overflow: hidden;
  }

  .search-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 8px 12px;
    background: #181825;
    font-size: 12px;
    color: #a6adc8;
  }

  .searching {
    color: #89b4fa;
  }

  .view-tabs {
    display: flex;
    gap: 8px;
    padding: 8px 12px;
    background: #181825;
    border-bottom: 1px solid #313244;
  }

  .tab-btn {
    flex: 1;
    padding: 6px 12px;
    background: #313244;
    border: 1px solid #45475a;
    border-radius: 6px;
    color: #a6adc8;
    font-size: 13px;
    cursor: pointer;
    transition: all 0.2s;
  }

  .tab-btn:hover {
    background: #45475a;
    color: #cdd6f4;
  }

  .tab-btn.active {
    background: #89b4fa;
    border-color: #89b4fa;
    color: #1e1e2e;
    font-weight: 500;
  }

  .tag-filter {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 8px 12px;
    background: #1e1e2e;
    border-bottom: 1px solid #313244;
  }

  .tag-badge {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    padding: 2px 8px;
    background: #313244;
    border-radius: 12px;
    font-size: 12px;
    color: #cdd6f4;
  }

  .tag-badge.active {
    background: #fab387;
    color: #1e1e2e;
    font-weight: 500;
  }

  .tag-close {
    border: none;
    background: transparent;
    color: inherit;
    cursor: pointer;
    font-size: 10px;
    padding: 0 2px;
    line-height: 1;
  }

  .tag-filter-label {
    font-size: 12px;
    color: #a6adc8;
  }

  .tag-cloud {
    flex: 1;
    padding: 16px;
    display: flex;
    flex-wrap: wrap;
    align-content: flex-start;
    gap: 8px;
    overflow-y: auto;
  }

  .tag-item {
    padding: 6px 12px;
    background: #313244;
    border: 1px solid #45475a;
    border-radius: 16px;
    color: #cdd6f4;
    cursor: pointer;
    transition: all 0.2s;
    display: inline-flex;
    align-items: center;
    gap: 4px;
  }

  .tag-item:hover {
    background: #45475a;
    border-color: #89b4fa;
  }

  .tag-item.active {
    background: #89b4fa;
    border-color: #89b4fa;
    color: #1e1e2e;
  }

  .tag-count {
    font-size: 11px;
    opacity: 0.8;
  }

  .hint {
    font-size: 11px;
    color: #6c7086;
    margin-top: 8px;
  }

  .result-count {
    color: #a6adc8;
  }

  .search-list {
    flex: 1;
    overflow-y: auto;
  }

  .search-item {
    padding: 10px 12px;
    cursor: pointer;
    border-bottom: 1px solid #181825;
    transition: background 0.2s;
  }

  .search-item:hover {
    background: #313244;
  }

  .search-file {
    font-size: 13px;
    font-weight: 500;
    color: #89b4fa;
    margin-bottom: 4px;
  }

  .search-line {
    font-size: 12px;
    color: #a6adc8;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .line-num {
    color: #fab387;
    margin-right: 4px;
  }

  :global(.highlight) {
    background: #f9e2af;
    color: #1e1e2e;
    padding: 0 2px;
    border-radius: 2px;
  }

  .no-results {
    padding: 24px 16px;
    text-align: center;
    color: #6c7086;
    font-size: 13px;
  }

  .sidebar-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 16px;
    border-bottom: 1px solid #313244;
  }

  .sidebar-header h2 {
    font-size: 18px;
    font-weight: 600;
  }

  .actions {
    display: flex;
    gap: 4px;
  }

  .icon-btn {
    width: 32px;
    height: 32px;
    border: none;
    background: transparent;
    color: #cdd6f4;
    border-radius: 6px;
    cursor: pointer;
    font-size: 16px;
    display: flex;
    align-items: center;
    justify-content: center;
    transition: background 0.2s;
  }

  .icon-btn:hover {
    background: #313244;
  }

  .current-dir {
    padding: 12px 16px;
    font-size: 12px;
    color: #a6adc8;
    background: #181825;
    border-bottom: 1px solid #313244;
    word-break: break-all;
  }

  .file-list {
    flex: 1;
    overflow-y: auto;
  }

  .file-item {
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding: 10px 16px;
    cursor: pointer;
    transition: background 0.2s;
    border-bottom: 1px solid #181825;
  }

  .file-item:hover {
    background: #313244;
  }

  .file-item.active {
    background: #89b4fa;
    color: #1e1e2e;
  }

  .file-main {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .file-icon {
    font-size: 14px;
  }

  .file-name {
    font-size: 14px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    flex: 1;
  }

  .file-tags {
    display: flex;
    gap: 4px;
    flex-wrap: wrap;
    padding-left: 22px;
  }

  .file-tag {
    font-size: 10px;
    padding: 1px 6px;
    background: rgba(137, 180, 250, 0.2);
    border-radius: 8px;
    color: #89b4fa;
  }

  .file-item.active .file-tag {
    background: rgba(30, 30, 46, 0.3);
    color: #1e1e2e;
  }

  .empty-state {
    padding: 32px 16px;
    text-align: center;
    color: #6c7086;
  }

  .empty-state p {
    margin-bottom: 16px;
  }

  .primary-btn {
    padding: 8px 16px;
    background: #89b4fa;
    color: #1e1e2e;
    border: none;
    border-radius: 6px;
    cursor: pointer;
    font-size: 14px;
    font-weight: 500;
    transition: background 0.2s;
  }

  .primary-btn:hover {
    background: #b4befe;
  }
</style>
