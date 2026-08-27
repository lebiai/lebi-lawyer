import 'package:flutter_riverpod/flutter_riverpod.dart';

import 'package:hermes_app/data/models/file_entry.dart';
import 'package:hermes_app/ui/features/connection/view_models/connection_providers.dart';

/// Provides a list of [FileEntry] for a given directory [path] (relative to
/// workspace root). Auto-disposes when the widget leaves the tree.
final fileListProvider =
    FutureProvider.autoDispose.family<List<FileEntry>, String>((ref, path) async {
  return ref.read(hermesClientProvider).listFiles(path: path);
});

/// Provides a [FilePreview] for a given file [path].
final filePreviewProvider =
    FutureProvider.autoDispose.family<FilePreview, String>((ref, path) async {
  return ref.read(hermesClientProvider).previewFile(path);
});

/// Provides search results across the workspace.
/// Returns an empty list when [keyword] is empty so that Riverpod
/// unconditional watches do not trigger an unnecessary API call in
/// browse mode.
final fileSearchProvider =
    FutureProvider.autoDispose.family<List<SearchResult>, String>(
        (ref, keyword) async {
  if (keyword.trim().isEmpty) return [];
  return ref.read(hermesClientProvider).searchFiles(keyword);
});

/// Notifier that holds the current directory path in the file explorer.
final currentDirProvider = StateProvider<String>((ref) => '');

/// Notifier that holds the current search keyword (empty = browse mode).
final searchKeywordProvider = StateProvider<String>((ref) => '');
