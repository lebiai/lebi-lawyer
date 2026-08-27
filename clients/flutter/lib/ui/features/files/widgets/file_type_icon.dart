import 'package:flutter/material.dart';

import 'package:hermes_app/data/models/file_entry.dart';

/// Returns a widget‑appropriate icon for a [FileEntry] based on its [isDir]
/// flag and [extension].
class FileTypeIcon extends StatelessWidget {
  const FileTypeIcon(this.entry, {super.key, this.size = 24});

  final FileEntry entry;
  final double size;

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    final icon = _resolve();
    final color = entry.isDir
        ? scheme.primary
        : _isImage
            ? scheme.tertiary
            : scheme.onSurfaceVariant;
    return Icon(icon, size: size, color: color);
  }

  bool get _isImage => const {'png', 'jpg', 'jpeg', 'gif', 'webp', 'bmp', 'svg'}
      .contains(entry.extension.toLowerCase());

  bool get _isAudio => const {'mp3', 'wav', 'ogg', 'flac', 'aac'}
      .contains(entry.extension.toLowerCase());

  bool get _isVideo => const {'mp4', 'mov', 'avi', 'mkv', 'webm'}
      .contains(entry.extension.toLowerCase());

  bool get _isCode => const {'dart', 'rs', 'py', 'ts', 'js', 'go', 'c', 'cpp', 'h',
          'java', 'kt', 'swift', 'rb', 'sh', 'yaml', 'yml', 'toml', 'json', 'xml',
          'css', 'html', 'scss', 'sass', 'sql', 'r', 'lua', 'hs', 'ex'}
      .contains(entry.extension.toLowerCase());

  bool get _isDoc => const {'md', 'txt', 'doc', 'docx', 'pdf', 'ppt', 'pptx',
          'xls', 'xlsx', 'csv', 'rtf'}
      .contains(entry.extension.toLowerCase());

  IconData _resolve() {
    if (entry.isDir) return Icons.folder_rounded;
    if (_isImage) return Icons.image_rounded;
    if (_isAudio) return Icons.audiotrack_rounded;
    if (_isVideo) return Icons.videocam_rounded;
    if (_isCode) return Icons.code_rounded;
    if (_isDoc) return Icons.description_rounded;
    return Icons.insert_drive_file_outlined;
  }
}
