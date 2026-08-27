import 'package:flutter/material.dart';
import 'package:flutter/services.dart';

import 'package:hermes_app/data/models/template.dart';
import 'package:hermes_app/ui/theme/app_dimensions.dart';
import 'package:hermes_app/ui/widgets/app_markdown.dart';

/// Shows the result of rendering or exporting a template.
///
/// Supports both preview (render) and export (DOCX) modes.  In preview mode
/// the rendered Markdown is shown; in export mode a success summary is
/// displayed along with a file path.
class TemplateApplyScreen extends StatelessWidget {
  const TemplateApplyScreen({
    super.key,
    required this.templateName,
    this.renderResult,
    this.exportResult,
    this.exportEnabled = false,
  });

  final String templateName;
  final RenderResult? renderResult;
  final ExportResult? exportResult;
  final bool exportEnabled;

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;

    return Scaffold(
      appBar: AppBar(
        title: Text(exportEnabled ? '导出完成' : '渲染预览'),
      ),
      body: SingleChildScrollView(
        padding: const EdgeInsets.all(HermesSpacing.lg),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            // Header
            Row(
              children: [
                Icon(
                  exportEnabled ? Icons.check_circle : Icons.visibility,
                  color: exportEnabled ? Colors.green : scheme.primary,
                  size: 24,
                ),
                const SizedBox(width: HermesSpacing.md),
                Expanded(
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      Text(
                        exportEnabled ? '导出成功' : '渲染完成',
                        style: const TextStyle(
                            fontSize: 16, fontWeight: FontWeight.w600),
                      ),
                      Text(
                        templateName,
                        style: TextStyle(
                            fontSize: 13,
                            color: scheme.onSurfaceVariant),
                      ),
                    ],
                  ),
                ),
              ],
            ),
            if (exportResult != null) ...[
              const SizedBox(height: HermesSpacing.lg),
              Container(
                width: double.infinity,
                padding: const EdgeInsets.all(HermesSpacing.md),
                decoration: BoxDecoration(
                  color: scheme.surfaceContainerHighest.withValues(alpha: 0.5),
                  borderRadius: BorderRadius.circular(HermesRadius.md),
                ),
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    _InfoRow('文件名', exportResult!.name),
                    const SizedBox(height: HermesSpacing.sm),
                    _InfoRow('保存路径', exportResult!.path),
                  ],
                ),
              ),
              const SizedBox(height: HermesSpacing.md),
              SizedBox(
                width: double.infinity,
                child: OutlinedButton.icon(
                  icon: const Icon(Icons.copy_outlined, size: 18),
                  label: const Text('复制路径'),
                  onPressed: () {
                    Clipboard.setData(
                        ClipboardData(text: exportResult!.path));
                    ScaffoldMessenger.of(context).showSnackBar(
                      const SnackBar(content: Text('路径已复制')),
                    );
                  },
                ),
              ),
            ],
            // Warnings
            if (renderResult?.warnings.isNotEmpty == true ||
                exportResult?.warnings.isNotEmpty == true) ...[
              const SizedBox(height: HermesSpacing.lg),
              Text('警告',
                  style: TextStyle(
                      fontSize: 14,
                      fontWeight: FontWeight.w600,
                      color: Colors.orange)),
              const SizedBox(height: HermesSpacing.sm),
              Container(
                width: double.infinity,
                padding: const EdgeInsets.all(HermesSpacing.md),
                decoration: BoxDecoration(
                  color: Colors.orange.withValues(alpha: 0.08),
                  borderRadius: BorderRadius.circular(HermesRadius.md),
                  border: Border.all(
                      color: Colors.orange.withValues(alpha: 0.3)),
                ),
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    for (final w
                        in (renderResult?.warnings ?? exportResult?.warnings ?? []))
                      Padding(
                        padding: const EdgeInsets.only(bottom: 4),
                        child: Row(
                          crossAxisAlignment: CrossAxisAlignment.start,
                          children: [
                            const Text('⚠️ ', style: TextStyle(fontSize: 13)),
                            Expanded(
                              child: Text(w,
                                  style: const TextStyle(fontSize: 13)),
                            ),
                          ],
                        ),
                      ),
                  ],
                ),
              ),
            ],
            // Rendered content
            if (renderResult != null && renderResult.body.isNotEmpty) ...[
              const SizedBox(height: HermesSpacing.lg),
              const Divider(),
              const SizedBox(height: HermesSpacing.md),
              Text('渲染结果',
                  style: TextStyle(
                      fontSize: 14,
                      fontWeight: FontWeight.w600,
                      color: scheme.onSurface)),
              const SizedBox(height: HermesSpacing.md),
              Container(
                width: double.infinity,
                padding: const EdgeInsets.all(HermesSpacing.md),
                decoration: BoxDecoration(
                  color: scheme.surfaceContainerHighest.withValues(alpha: 0.3),
                  borderRadius: BorderRadius.circular(HermesRadius.md),
                ),
                child: AppMarkdown(
                  data: renderResult.body,
                  shrinkWrap: true,
                ),
              ),
            ],
          ],
        ),
      ),
    );
  }
}

class _InfoRow extends StatelessWidget {
  const _InfoRow(this.label, this.value);

  final String label;
  final String value;

  @override
  Widget build(BuildContext context) {
    return Row(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        SizedBox(
          width: 64,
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
    );
  }
}
