import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import 'package:hermes_app/data/models/file_entry.dart';
import 'package:hermes_app/ui/features/files/view_models/file_providers.dart';
import 'package:hermes_app/ui/features/files/widgets/file_type_icon.dart';
import 'package:hermes_app/ui/theme/app_dimensions.dart';
import 'package:hermes_app/ui/widgets/app_markdown.dart';

/// Preview the content of a single file.  Supports text/markdown rendering
/// as well as metadata display for binary/image files.
class FilePreviewScreen extends ConsumerWidget {
  const FilePreviewScreen({super.key, required this.entry});

  final FileEntry entry;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final scheme = Theme.of(context).colorScheme;
    final preview = ref.watch(filePreviewProvider(entry.relativePath));

    return Scaffold(
      appBar: AppBar(
        title: Row(
          children: [
            FileTypeIcon(entry, size: 20),
            const SizedBox(width: HermesSpacing.sm),
            Flexible(
              child: Text(
                entry.name,
                overflow: TextOverflow.ellipsis,
              ),
            ),
          ],
        ),
        actions: [
          if (preview is AsyncData<FilePreview>)
            Padding(
              padding: const EdgeInsets.only(right: HermesSpacing.sm),
              child: Chip(
                label: Text(
                  preview.requireValue.previewType,
                  style: const TextStyle(fontSize: 11),
                ),
                visualDensity: VisualDensity.compact,
              ),
            ),
        ],
      ),
      body: preview.when(
        loading: () => const Center(
            child: CircularProgressIndicator(strokeWidth: 2)),
        error: (e, _) => Center(
          child: Padding(
            padding: const EdgeInsets.all(HermesSpacing.xl),
            child: Column(
              mainAxisSize: MainAxisSize.min,
              children: [
                Icon(Icons.error_outline,
                    size: 48,
                    color: scheme.error.withValues(alpha: 0.6)),
                const SizedBox(height: HermesSpacing.md),
                Text('预览失败',
                    style: TextStyle(color: scheme.error, fontSize: 15)),
                const SizedBox(height: HermesSpacing.sm),
                Text('$e',
                    textAlign: TextAlign.center,
                    style: TextStyle(
                        color: scheme.onSurfaceVariant, fontSize: 13)),
              ],
            ),
          ),
        ),
        data: (p) => _buildPreviewBody(context, p, scheme),
      ),
    );
  }

  Widget _buildPreviewBody(
      BuildContext context, FilePreview preview, ColorScheme scheme) {
    final type = preview.previewType;

    // Binary / image metadata → info card
    if (type == 'BinaryMetadata' || type == 'ImageMetadata') {
      return SingleChildScrollView(
        padding: const EdgeInsets.all(HermesSpacing.lg),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            _MetaRow('文件名', entry.name),
            _MetaRow('路径', entry.relativePath),
            _MetaRow('大小', entry.sizeFormatted),
            _MetaRow('类型', entry.mimeType),
            _MetaRow('修改时间', entry.modifiedAt),
            if (preview.content.isNotEmpty) ...[
              const SizedBox(height: HermesSpacing.lg),
              const Divider(),
              const SizedBox(height: HermesSpacing.sm),
              Text('预览内容',
                  style: TextStyle(
                      fontWeight: FontWeight.w600,
                      color: scheme.onSurface)),
              const SizedBox(height: HermesSpacing.sm),
              Text(preview.content,
                  style: TextStyle(
                      fontSize: 13, color: scheme.onSurfaceVariant)),
            ],
          ],
        ),
      );
    }

    // Text / Markdown content
    return SingleChildScrollView(
      padding: const EdgeInsets.all(HermesSpacing.lg),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          // Metadata header
          Container(
            padding: const EdgeInsets.all(HermesSpacing.md),
            decoration: BoxDecoration(
              color: scheme.surfaceContainerHighest.withValues(alpha: 0.5),
              borderRadius: BorderRadius.circular(HermesRadius.md),
            ),
            child: Wrap(
              spacing: HermesSpacing.lg,
              runSpacing: HermesSpacing.sm,
              children: [
                Text('${entry.sizeFormatted}',
                    style: TextStyle(
                        fontSize: 12, color: scheme.onSurfaceVariant)),
                Text('修改于 ${entry.modifiedAt}',
                    style: TextStyle(
                        fontSize: 12, color: scheme.onSurfaceVariant)),
                if (preview.truncated)
                  Container(
                    padding: const EdgeInsets.symmetric(
                        horizontal: 6, vertical: 1),
                    decoration: BoxDecoration(
                      color: scheme.tertiaryContainer,
                      borderRadius: BorderRadius.circular(4),
                    ),
                    child: Text('截断',
                        style: TextStyle(
                            fontSize: 11,
                            color: scheme.onTertiaryContainer)),
                  ),
              ],
            ),
          ),
          const SizedBox(height: HermesSpacing.lg),
          // Content
          AppMarkdown(data: preview.content),
        ],
      ),
    );
  }
}

class _MetaRow extends StatelessWidget {
  const _MetaRow(this.label, this.value);

  final String label;
  final String value;

  @override
  Widget build(BuildContext context) {
    return Padding(
      padding: const EdgeInsets.only(bottom: 8),
      child: Row(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          SizedBox(
            width: 72,
            child: Text(label,
                style: TextStyle(
                    fontSize: 13,
                    fontWeight: FontWeight.w500,
                    color: Theme.of(context).colorScheme.onSurfaceVariant)),
          ),
          Expanded(
            child: Text(value,
                style: TextStyle(
                    fontSize: 13,
                    color: Theme.of(context).colorScheme.onSurface)),
          ),
        ],
      ),
    );
  }
}
