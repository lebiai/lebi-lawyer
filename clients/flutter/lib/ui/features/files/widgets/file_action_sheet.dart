import 'package:flutter/material.dart';

import 'package:hermes_app/data/models/file_entry.dart';
import 'package:hermes_app/ui/theme/app_dimensions.dart';

/// Modal bottom sheet with file/folder operations.
class FileActionSheet {
  FileActionSheet._();

  /// Shows the action sheet and returns the selected action, or null on
  /// dismiss.
  static Future<FileAction?> show(
      BuildContext context, FileEntry entry) {
    return showModalBottomSheet<FileAction>(
      context: context,
      builder: (_) => _SheetBody(entry: entry),
    );
  }

  /// Convenience: shows a confirm dialog for destructive actions.
  static Future<bool> confirmDelete(
      BuildContext context, FileEntry entry) async {
    final confirmed = await showDialog<bool>(
      context: context,
      builder: (ctx) => AlertDialog(
        title: Text('删除 ${entry.isDir ? "文件夹" : "文件"}'),
        content: Text(
          entry.isDir
              ? '确定要删除文件夹「${entry.name}」及其所有内容吗？此操作不可撤销。'
              : '确定要删除文件「${entry.name}」吗？此操作不可撤销。',
        ),
        actions: [
          TextButton(
            onPressed: () => Navigator.pop(ctx, false),
            child: const Text('取消'),
          ),
          FilledButton(
            onPressed: () => Navigator.pop(ctx, true),
            style: FilledButton.styleFrom(
                backgroundColor: Theme.of(ctx).colorScheme.error),
            child: const Text('删除'),
          ),
        ],
      ),
    );
    return confirmed ?? false;
  }

  /// Shows a dialog for creating a new folder.
  static Future<String?> showMkdirDialog(BuildContext context) {
    final ctrl = TextEditingController();
    return showDialog<String>(
      context: context,
      builder: (ctx) => AlertDialog(
        title: const Text('新建文件夹'),
        content: TextField(
          controller: ctrl,
          autofocus: true,
          decoration: const InputDecoration(
            labelText: '文件夹名称',
            hintText: '输入名称…',
          ),
          onSubmitted: (v) => Navigator.pop(ctx, v.trim()),
        ),
        actions: [
          TextButton(
            onPressed: () => Navigator.pop(ctx),
            child: const Text('取消'),
          ),
          FilledButton(
            onPressed: () => Navigator.pop(ctx, ctrl.text.trim()),
            child: const Text('创建'),
          ),
        ],
      ),
    );
  }

  /// Shows a dialog for renaming/moving a file.
  static Future<String?> showRenameDialog(
      BuildContext context, FileEntry entry) {
    final ctrl = TextEditingController(text: entry.name);
    return showDialog<String>(
      context: context,
      builder: (ctx) => AlertDialog(
        title: const Text('重命名'),
        content: TextField(
          controller: ctrl,
          autofocus: true,
          decoration: const InputDecoration(
            labelText: '新名称',
            hintText: entry.name,
          ),
          onSubmitted: (v) => Navigator.pop(ctx, v.trim()),
        ),
        actions: [
          TextButton(
            onPressed: () => Navigator.pop(ctx),
            child: const Text('取消'),
          ),
          FilledButton(
            onPressed: () => Navigator.pop(ctx, ctrl.text.trim()),
            child: const Text('确认'),
          ),
        ],
      ),
    );
  }
}

/// Available actions from the file action sheet.
enum FileAction {
  preview,
  copy,
  move,
  rename,
  delete,
}

class _SheetBody extends StatelessWidget {
  const _SheetBody({required this.entry});

  final FileEntry entry;

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    return SafeArea(
      child: Padding(
        padding: const EdgeInsets.symmetric(vertical: HermesSpacing.sm),
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            // Handle
            Container(
              width: 36,
              height: 4,
              decoration: BoxDecoration(
                color: scheme.onSurfaceVariant.withValues(alpha: 0.3),
                borderRadius: BorderRadius.circular(2),
              ),
            ),
            const SizedBox(height: HermesSpacing.md),
            // File name header
            Padding(
              padding: const EdgeInsets.symmetric(horizontal: HermesSpacing.lg),
              child: Text(
                entry.name,
                maxLines: 2,
                overflow: TextOverflow.ellipsis,
                textAlign: TextAlign.center,
                style: const TextStyle(
                    fontSize: 15, fontWeight: FontWeight.w600),
              ),
            ),
            const SizedBox(height: HermesSpacing.sm),
            Divider(height: 1, color: scheme.outlineVariant),
            const SizedBox(height: HermesSpacing.sm),
            // Actions
            if (!entry.isDir) _action(context, Icons.visibility_outlined, '预览',
                FileAction.preview),
            _action(context, Icons.content_copy_outlined, '复制路径', FileAction.copy),
            _action(context, Icons.drive_file_move_outline, '移动', FileAction.move),
            _action(context, Icons.edit_outlined, '重命名', FileAction.rename),
            _action(context, Icons.delete_outline, '删除', FileAction.delete,
                isDestructive: true),
          ],
        ),
      ),
    );
  }

  Widget _action(BuildContext context, IconData icon, String label,
      FileAction action,
      {bool isDestructive = false}) {
    final scheme = Theme.of(context).colorScheme;
    return ListTile(
      leading: Icon(icon, size: 20,
          color: isDestructive ? scheme.error : scheme.onSurfaceVariant),
      title: Text(
        label,
        style: TextStyle(
          fontSize: 14,
          color: isDestructive ? scheme.error : scheme.onSurface,
        ),
      ),
      dense: true,
      onTap: () => Navigator.pop(context, action),
    );
  }
}
