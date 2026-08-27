import 'package:flutter/material.dart';

import 'package:hermes_app/data/models/file_entry.dart';
import 'package:hermes_app/ui/features/files/widgets/file_type_icon.dart';
import 'package:hermes_app/ui/theme/app_dimensions.dart';

/// File/folder list tile with icon, name, size, and modified date.
class FileListTile extends StatelessWidget {
  const FileListTile({
    super.key,
    required this.entry,
    required this.onTap,
    required this.onLongPress,
  });

  final FileEntry entry;
  final VoidCallback onTap;
  final VoidCallback onLongPress;

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    final tt = Theme.of(context).textTheme;

    return Material(
      color: Colors.transparent,
      child: InkWell(
        onTap: onTap,
        onLongPress: onLongPress,
        child: Padding(
          padding: const EdgeInsets.symmetric(
              horizontal: HermesSpacing.md, vertical: HermesSpacing.sm + 2),
          child: Row(
            children: [
              FileTypeIcon(entry, size: 22),
              const SizedBox(width: HermesSpacing.md),
              Expanded(
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  mainAxisSize: MainAxisSize.min,
                  children: [
                    Text(
                      entry.name,
                      maxLines: 1,
                      overflow: TextOverflow.ellipsis,
                      style: tt.bodyMedium?.copyWith(
                        fontWeight: FontWeight.w500,
                      ),
                    ),
                    if (!entry.isDir) ...[
                      const SizedBox(height: 2),
                      Text(
                        '${entry.sizeFormatted}  ·  ${entry.modifiedAt.isNotEmpty ? _formatDate(entry.modifiedAt) : ''}',
                        maxLines: 1,
                        overflow: TextOverflow.ellipsis,
                        style: tt.labelSmall?.copyWith(
                          color: scheme.onSurfaceVariant,
                        ),
                      ),
                    ],
                  ],
                ),
              ),
              if (entry.isDir)
                Icon(Icons.chevron_right,
                    size: 18, color: scheme.onSurfaceVariant.withValues(alpha: 0.5)),
            ],
          ),
        ),
      ),
    );
  }

  String _formatDate(String iso) {
    try {
      final dt = DateTime.parse(iso);
      return '${dt.month}/${dt.day} ${dt.hour.toString().padLeft(2, '0')}:${dt.minute.toString().padLeft(2, '0')}';
    } catch (_) {
      return iso;
    }
  }
}
