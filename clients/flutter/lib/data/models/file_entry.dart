import 'package:flutter/foundation.dart';

/// Mirrors `hermes_files::FileEntry` (camelCase JSON).
@immutable
class FileEntry {
  const FileEntry({
    required this.name,
    required this.path,
    required this.relativePath,
    required this.isDir,
    required this.isSymlink,
    required this.size,
    required this.modifiedAt,
    required this.mimeType,
    required this.extension,
  });

  final String name;
  final String path;
  final String relativePath;
  final bool isDir;
  final bool isSymlink;
  final int size;
  final String modifiedAt;
  final String mimeType;
  final String extension;

  String get sizeFormatted {
    if (isDir) return '';
    if (size < 1024) return '$size B';
    if (size < 1024 * 1024) return '${(size / 1024).toStringAsFixed(1)} KB';
    return '${(size / (1024 * 1024)).toStringAsFixed(1)} MB';
  }

  factory FileEntry.fromJson(Map<String, dynamic> j) => FileEntry(
        name: j['name'] as String? ?? '',
        path: j['path'] as String? ?? '',
        relativePath: j['relativePath'] as String? ?? '',
        isDir: j['isDir'] as bool? ?? false,
        isSymlink: j['isSymlink'] as bool? ?? false,
        size: (j['size'] as num?)?.toInt() ?? 0,
        modifiedAt: j['modifiedAt'] as String? ?? '',
        mimeType: j['mimeType'] as String? ?? '',
        extension: j['extension'] as String? ?? '',
      );
}

/// Mirrors `hermes_files::FilePreview` (camelCase JSON).
@immutable
class FilePreview {
  const FilePreview({
    required this.entry,
    required this.previewType,
    required this.content,
    required this.truncated,
  });

  final FileEntry entry;
  final String previewType;
  final String content;
  final bool truncated;

  factory FilePreview.fromJson(Map<String, dynamic> j) => FilePreview(
        entry: FileEntry.fromJson(j['entry'] as Map<String, dynamic>? ?? {}),
        previewType: j['previewType'] as String? ?? 'BinaryMetadata',
        content: j['content'] as String? ?? '',
        truncated: j['truncated'] as bool? ?? false,
      );
}

/// Mirrors `hermes_files::SearchResult` (camelCase JSON).
@immutable
class SearchResult {
  const SearchResult({
    required this.entry,
    this.matchContext,
    required this.matchType,
  });

  final FileEntry entry;
  final String? matchContext;
  final String matchType;

  factory SearchResult.fromJson(Map<String, dynamic> j) => SearchResult(
        entry: FileEntry.fromJson(j['entry'] as Map<String, dynamic>? ?? {}),
        matchContext: j['matchContext'] as String?,
        matchType: j['matchType'] as String? ?? 'FileName',
      );
}
