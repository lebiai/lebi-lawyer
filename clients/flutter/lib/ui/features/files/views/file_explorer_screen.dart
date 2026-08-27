import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import 'package:hermes_app/data/models/file_entry.dart';
import 'package:hermes_app/ui/features/files/view_models/file_providers.dart';
import 'package:hermes_app/ui/features/files/views/file_preview_screen.dart';
import 'package:hermes_app/ui/features/files/widgets/breadcrumb_nav.dart';
import 'package:hermes_app/ui/features/files/widgets/file_action_sheet.dart';
import 'package:hermes_app/ui/features/files/widgets/file_list_tile.dart';
import 'package:hermes_app/ui/theme/app_dimensions.dart';
import 'package:hermes_app/ui/features/connection/view_models/connection_providers.dart';

/// Workspace file browser with breadcrumb navigation, search, and long‑press
/// actions.
class FileExplorerScreen extends ConsumerStatefulWidget {
  const FileExplorerScreen({super.key});

  @override
  ConsumerState<FileExplorerScreen> createState() => _FileExplorerScreenState();
}

class _FileExplorerScreenState extends ConsumerState<FileExplorerScreen> {
  final _searchCtrl = TextEditingController();
  bool _searching = false;

  @override
  void dispose() {
    _searchCtrl.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    final currentPath = ref.watch(currentDirProvider);
    final keyword = ref.watch(searchKeywordProvider);

    // Riverpod requires all ref.watch calls to be unconditional.
    final isSearchMode = keyword.isNotEmpty;
    // Watched unconditionally — results may be unused in one branch.
    final fileEntries = ref.watch(fileListProvider(currentPath));
    final searchResultEntries = ref.watch(fileSearchProvider(keyword));

    final AsyncValue<List<FileEntry>> files;
    final AsyncValue<List<SearchResult>>? searchResults;

    if (isSearchMode) {
      files = const AsyncValue.data([]);
      searchResults = searchResultEntries;
    } else {
      files = fileEntries;
      searchResults = null;
    }

    return Scaffold(
      appBar: AppBar(
        title: _searching
            ? TextField(
                controller: _searchCtrl,
                autofocus: true,
                decoration: const InputDecoration(
                  hintText: '搜索文件…',
                  border: InputBorder.none,
                ),
                onSubmitted: (v) {
                  ref.read(searchKeywordProvider.notifier).state = v.trim();
                },
              )
            : const Text('文件管理'),
        actions: [
          IconButton(
            icon: Icon(_searching ? Icons.close : Icons.search),
            tooltip: _searching ? '关闭搜索' : '搜索',
            onPressed: () {
              setState(() {
                _searching = !_searching;
                if (!_searching) {
                  _searchCtrl.clear();
                  ref.read(searchKeywordProvider.notifier).state = '';
                }
              });
            },
          ),
          if (!_searching)
            IconButton(
              icon: const Icon(Icons.create_new_folder_outlined),
              tooltip: '新建文件夹',
              onPressed: () => _mkdir(),
            ),
          if (!_searching)
            IconButton(
              icon: const Icon(Icons.refresh),
              tooltip: '刷新',
              onPressed: () => _refresh(),
            ),
        ],
      ),
      body: Column(
        children: [
          // Breadcrumb (hide in search mode)
          if (!_searching)
            Container(
              width: double.infinity,
              padding: const EdgeInsets.symmetric(
                  horizontal: HermesSpacing.md, vertical: HermesSpacing.xs),
              decoration: BoxDecoration(
                border: Border(
                    bottom: BorderSide(color: scheme.outlineVariant, width: 0.5)),
              ),
              child: BreadcrumbNav(
                path: currentPath,
                onNavigate: (p) {
                  ref.read(currentDirProvider.notifier).state = p;
                },
              ),
            ),
          // File list
          Expanded(
            child: isSearchMode
                ? _buildSearchResults(scheme, searchResults!)
                : _buildFileList(scheme, files, currentPath),
          ),
        ],
      ),
    );
  }

  // ---- file list body -------------------------------------------------------

  Widget _buildFileList(
      ColorScheme scheme, AsyncValue<List<FileEntry>> files, String currentPath) {
    return files.when(
      loading: () => const Center(
          child: CircularProgressIndicator(strokeWidth: 2)),
      error: (e, _) => Center(
        child: Padding(
          padding: const EdgeInsets.all(HermesSpacing.xl),
          child: Text('加载失败\n$e',
              textAlign: TextAlign.center,
              style: TextStyle(color: scheme.error, fontSize: 13)),
        ),
      ),
      data: (list) {
        if (list.isEmpty) {
          return Center(
            child: Column(
              mainAxisSize: MainAxisSize.min,
              children: [
                Icon(Icons.folder_open_outlined,
                    size: 48,
                    color: scheme.onSurfaceVariant.withValues(alpha: 0.3)),
                const SizedBox(height: HermesSpacing.md),
                Text('此文件夹为空',
                    style: TextStyle(color: scheme.onSurfaceVariant)),
              ],
            ),
          );
        }
        // Sort: directories first, then files alphabetically
        final sorted = List<FileEntry>.from(list)
          ..sort((a, b) {
            if (a.isDir && !b.isDir) return -1;
            if (!a.isDir && b.isDir) return 1;
            return a.name.toLowerCase().compareTo(b.name.toLowerCase());
          });
        return RefreshIndicator(
          onRefresh: () async {
            ref.invalidate(fileListProvider(currentPath));
          },
          child: ListView.separated(
            padding: const EdgeInsets.symmetric(vertical: HermesSpacing.sm),
            itemCount: sorted.length,
            separatorBuilder: (_, __) =>
                Divider(height: 1, indent: HermesSpacing.xl + 32,
                    color: scheme.outlineVariant.withValues(alpha: 0.5)),
            itemBuilder: (ctx, i) {
              final entry = sorted[i];
              return FileListTile(
                entry: entry,
                onTap: () => _onTap(entry, currentPath),
                onLongPress: () => _onLongPress(entry),
              );
            },
          ),
        );
      },
    );
  }

  // ---- search results -------------------------------------------------------

  Widget _buildSearchResults(
      ColorScheme scheme, AsyncValue<List<SearchResult>> results) {
    return results.when(
      loading: () => const Center(
          child: CircularProgressIndicator(strokeWidth: 2)),
      error: (e, _) => Center(
        child: Padding(
          padding: const EdgeInsets.all(HermesSpacing.xl),
          child: Text('搜索失败\n$e',
              textAlign: TextAlign.center,
              style: TextStyle(color: scheme.error, fontSize: 13)),
        ),
      ),
      data: (list) {
        if (list.isEmpty) {
          return Center(
            child: Column(
              mainAxisSize: MainAxisSize.min,
              children: [
                Icon(Icons.search_off_outlined,
                    size: 48,
                    color: scheme.onSurfaceVariant.withValues(alpha: 0.3)),
                const SizedBox(height: HermesSpacing.md),
                Text('未找到匹配的文件',
                    style: TextStyle(color: scheme.onSurfaceVariant)),
              ],
            ),
          );
        }
        return ListView.separated(
          padding: const EdgeInsets.symmetric(vertical: HermesSpacing.sm),
          itemCount: list.length,
          separatorBuilder: (_, __) =>
              Divider(height: 1, indent: HermesSpacing.xl + 32,
                  color: scheme.outlineVariant.withValues(alpha: 0.5)),
          itemBuilder: (ctx, i) {
            final sr = list[i];
            return FileListTile(
              entry: sr.entry,
              onTap: () {
                if (sr.entry.isDir) {
                  ref.read(currentDirProvider.notifier).state = sr.entry.relativePath;
                  ref.read(searchKeywordProvider.notifier).state = '';
                  setState(() {
                    _searching = false;
                    _searchCtrl.clear();
                  });
                } else {
                  _openPreview(sr.entry);
                }
              },
              onLongPress: () => _onLongPress(sr.entry),
            );
          },
        );
      },
    );
  }

  // ---- actions --------------------------------------------------------------

  void _onTap(FileEntry entry, String currentPath) {
    if (entry.isDir) {
      ref.read(currentDirProvider.notifier).state = entry.relativePath;
    } else {
      _openPreview(entry);
    }
  }

  void _openPreview(FileEntry entry) {
    Navigator.of(context).push(
      MaterialPageRoute(
        builder: (_) => FilePreviewScreen(entry: entry),
      ),
    );
  }

  Future<void> _onLongPress(FileEntry entry) async {
    final action = await FileActionSheet.show(context, entry);
    if (action == null || !context.mounted) return;
    switch (action) {
      case FileAction.preview:
        _openPreview(entry);
      case FileAction.copy:
        _copyPath(entry);
      case FileAction.move:
        _moveFile(entry);
      case FileAction.rename:
        _renameFile(entry);
      case FileAction.delete:
        _deleteFile(entry);
    }
  }

  void _copyPath(FileEntry entry) {
    Clipboard.setData(ClipboardData(text: entry.relativePath));
    ScaffoldMessenger.of(context).showSnackBar(
      SnackBar(
        content: Text('已复制: ${entry.relativePath}'),
        duration: const Duration(seconds: 2),
      ),
    );
  }

  Future<void> _moveFile(FileEntry entry) async {
    final newName = await FileActionSheet.showRenameDialog(context, entry);
    if (newName == null || newName.isEmpty || !context.mounted) return;
    final parts = entry.relativePath.split('/');
    parts.removeLast();
    parts.add(newName);
    final target = parts.join('/');
    try {
      await ref.read(hermesClientProvider).moveFile(entry.relativePath, target);
      _refresh();
      if (context.mounted) {
        ScaffoldMessenger.of(context).showSnackBar(
          const SnackBar(content: Text('移动成功')),
        );
      }
    } on Object catch (e) {
      if (context.mounted) {
        ScaffoldMessenger.of(context).showSnackBar(
          SnackBar(content: Text('移动失败: $e')),
        );
      }
    }
  }

  Future<void> _renameFile(FileEntry entry) async {
    final newName = await FileActionSheet.showRenameDialog(context, entry);
    if (newName == null || newName.isEmpty || !context.mounted) return;
    final parts = entry.relativePath.split('/');
    parts.removeLast();
    parts.add(newName);
    final target = parts.join('/');
    try {
      await ref.read(hermesClientProvider).moveFile(entry.relativePath, target);
      _refresh();
      if (context.mounted) {
        ScaffoldMessenger.of(context).showSnackBar(
          const SnackBar(content: Text('重命名成功')),
        );
      }
    } on Object catch (e) {
      if (context.mounted) {
        ScaffoldMessenger.of(context).showSnackBar(
          SnackBar(content: Text('重命名失败: $e')),
        );
      }
    }
  }

  Future<void> _deleteFile(FileEntry entry) async {
    final confirm = await FileActionSheet.confirmDelete(context, entry);
    if (!confirm || !context.mounted) return;
    try {
      await ref.read(hermesClientProvider).deleteFile(entry.relativePath);
      _refresh();
      if (context.mounted) {
        ScaffoldMessenger.of(context).showSnackBar(
          SnackBar(content: Text('${entry.name} 已删除')),
        );
      }
    } on Object catch (e) {
      if (context.mounted) {
        ScaffoldMessenger.of(context).showSnackBar(
          SnackBar(content: Text('删除失败: $e')),
        );
      }
    }
  }

  Future<void> _mkdir() async {
    final name = await FileActionSheet.showMkdirDialog(context);
    if (name == null || name.isEmpty || !context.mounted) return;
    final currentPath = ref.read(currentDirProvider);
    final fullPath = currentPath.isEmpty ? name : '$currentPath/$name';
    try {
      await ref.read(hermesClientProvider).mkdir(fullPath);
      _refresh();
      if (context.mounted) {
        ScaffoldMessenger.of(context).showSnackBar(
          SnackBar(content: Text('文件夹 "$name" 已创建')),
        );
      }
    } on Object catch (e) {
      if (context.mounted) {
        ScaffoldMessenger.of(context).showSnackBar(
          SnackBar(content: Text('创建失败: $e')),
        );
      }
    }
  }

  void _refresh() {
    final currentPath = ref.read(currentDirProvider);
    ref.invalidate(fileListProvider(currentPath));
    final keyword = ref.read(searchKeywordProvider);
    if (keyword.isNotEmpty) {
      ref.invalidate(fileSearchProvider(keyword));
    }
  }
}
