import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import 'package:hermes_app/data/models/template.dart';
import 'package:hermes_app/ui/features/templates/view_models/template_providers.dart';
import 'package:hermes_app/ui/features/templates/views/template_apply_screen.dart';
import 'package:hermes_app/ui/features/templates/views/template_editor_screen.dart';
import 'package:hermes_app/ui/features/templates/widgets/variable_form_fields.dart';
import 'package:hermes_app/ui/theme/app_dimensions.dart';
import 'package:hermes_app/ui/widgets/app_markdown.dart';
import 'package:hermes_app/ui/features/connection/view_models/connection_providers.dart';

/// Template detail view: shows preview, variable form, and action buttons.
class TemplateDetailScreen extends ConsumerStatefulWidget {
  const TemplateDetailScreen({super.key, required this.templateName});

  final String templateName;

  @override
  ConsumerState<TemplateDetailScreen> createState() =>
      _TemplateDetailScreenState();
}

class _TemplateDetailScreenState extends ConsumerState<TemplateDetailScreen> {
  final _formKey = GlobalKey<FormState>();
  final _variableFormKey = GlobalKey<VariableFormFieldsState>();
  bool _saving = false;
  bool _showPreview = true;

  @override
  Widget build(BuildContext context) {
    final template = ref.watch(templateDetailProvider(widget.templateName));
    final scheme = Theme.of(context).colorScheme;

    return Scaffold(
      appBar: AppBar(
        title: template.whenOrNull(
              data: (t) => Text(t.name, overflow: TextOverflow.ellipsis),
            ) ??
            const Text('模板详情'),
        actions: [
          template.whenOrNull(
            data: (_) => IconButton(
              icon: const Icon(Icons.edit_outlined),
              tooltip: '编辑模板',
              onPressed: () => _editTemplate(),
            ),
          ),
        ],
      ),
      body: template.when(
        loading: () =>
            const Center(child: CircularProgressIndicator(strokeWidth: 2)),
        error: (e, _) => Center(
          child: Padding(
            padding: const EdgeInsets.all(HermesSpacing.xl),
            child: Text('加载失败\n$e',
                textAlign: TextAlign.center,
                style: TextStyle(color: scheme.error, fontSize: 13)),
          ),
        ),
        data: (t) => _buildBody(t, scheme),
      ),
    );
  }

  Widget _buildBody(TemplateItem t, ColorScheme scheme) {
    return Form(
      key: _formKey,
      child: Column(
        children: [
          Expanded(
            child: SingleChildScrollView(
              padding: const EdgeInsets.all(HermesSpacing.lg),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  // Description
                  if (t.description.isNotEmpty) ...[
                    Text(t.description,
                        style: TextStyle(
                            fontSize: 14,
                            color: scheme.onSurfaceVariant)),
                    const SizedBox(height: HermesSpacing.md),
                  ],
                  // Tags
                  if (t.tags.isNotEmpty) ...[
                    Wrap(
                      spacing: HermesSpacing.xs,
                      children: t.tags
                          .map((tag) => Chip(
                                label: Text(tag, style: const TextStyle(fontSize: 11)),
                                visualDensity: VisualDensity.compact,
                                materialGap: 0,
                              ))
                          .toList(),
                    ),
                    const SizedBox(height: HermesSpacing.md),
                  ],
                  // Preview toggle
                  InkWell(
                    borderRadius: BorderRadius.circular(HermesRadius.sm),
                    onTap: () =>
                        setState(() => _showPreview = !_showPreview),
                    child: Row(
                      children: [
                        Icon(
                          _showPreview
                              ? Icons.expand_less
                              : Icons.expand_more,
                          size: 18,
                          color: scheme.onSurfaceVariant,
                        ),
                        const SizedBox(width: 4),
                        Text(
                          _showPreview ? '收起预览' : '展开预览',
                          style: TextStyle(
                              fontSize: 12,
                              color: scheme.onSurfaceVariant),
                        ),
                      ],
                    ),
                  ),
                  if (_showPreview) ...[
                    const SizedBox(height: HermesSpacing.sm),
                    Container(
                      width: double.infinity,
                      padding: const EdgeInsets.all(HermesSpacing.md),
                      decoration: BoxDecoration(
                        color: scheme.surfaceContainerHighest
                            .withValues(alpha: 0.3),
                        borderRadius:
                            BorderRadius.circular(HermesRadius.md),
                      ),
                      child: AppMarkdown(
                        data: t.body,
                        shrinkWrap: true,
                      ),
                    ),
                  ],
                  const SizedBox(height: HermesSpacing.lg),
                  // Variable form
                  VariableFormFields(
                    key: _variableFormKey,
                    variables: t.variables,
                  ),
                  const SizedBox(height: HermesSpacing.xxl),
                ],
              ),
            ),
          ),
          // Bottom action bar
          _buildActionBar(t, scheme),
        ],
      ),
    );
  }

  Widget _buildActionBar(TemplateItem t, ColorScheme scheme) {
    return Container(
      padding: const EdgeInsets.fromLTRB(
          HermesSpacing.lg, HermesSpacing.sm, HermesSpacing.lg, HermesSpacing.lg),
      decoration: BoxDecoration(
        color: scheme.surface,
        border: Border(
            top: BorderSide(color: scheme.outlineVariant, width: 0.5)),
      ),
      child: Row(
        children: [
          Expanded(
            child: OutlinedButton.icon(
              icon: const Icon(Icons.preview, size: 18),
              label: const Text('预览渲染'),
              onPressed: _saving ? null : () => _previewRender(t),
            ),
          ),
          const SizedBox(width: HermesSpacing.md),
          Expanded(
            child: FilledButton.icon(
              icon: _saving
                  ? const SizedBox(
                      width: 16,
                      height: 16,
                      child:
                          CircularProgressIndicator(strokeWidth: 2))
                  : const Icon(Icons.file_download_outlined, size: 18),
              label: const Text('导出 DOCX'),
              onPressed: _saving ? null : () => _exportDocx(t),
            ),
          ),
        ],
      ),
    );
  }

  Map<String, String> _getValues() {
    return _variableFormKey.currentState?.values ?? {};
  }

  Future<void> _previewRender(TemplateItem t) async {
    final values = _getValues();
    setState(() => _saving = true);
    try {
      final result = await ref
          .read(hermesClientProvider)
          .renderTemplate(widget.templateName, values);
      if (!context.mounted) return;
      Navigator.of(context).push(
        MaterialPageRoute(
          builder: (_) => TemplateApplyScreen(
            templateName: widget.templateName,
            renderResult: result,
            exportEnabled: false,
          ),
        ),
      );
    } on Object catch (e) {
      if (context.mounted) {
        ScaffoldMessenger.of(context).showSnackBar(
          SnackBar(content: Text('渲染失败: $e')),
        );
      }
    } finally {
      if (mounted) setState(() => _saving = false);
    }
  }

  Future<void> _exportDocx(TemplateItem t) async {
    final values = _getValues();
    setState(() => _saving = true);
    try {
      final result = await ref
          .read(hermesClientProvider)
          .exportTemplateDocx(widget.templateName, values);
      if (!context.mounted) return;
      ScaffoldMessenger.of(context).showSnackBar(
        SnackBar(
          content: Text('已导出: ${result.name}'),
          duration: const Duration(seconds: 3),
        ),
      );
      // Show result screen
      Navigator.of(context).push(
        MaterialPageRoute(
          builder: (_) => TemplateApplyScreen(
            templateName: widget.templateName,
            exportResult: result,
            exportEnabled: true,
          ),
        ),
      );
    } on Object catch (e) {
      if (context.mounted) {
        ScaffoldMessenger.of(context).showSnackBar(
          SnackBar(content: Text('导出失败: $e')),
        );
      }
    } finally {
      if (mounted) setState(() => _saving = false);
    }
  }

  void _editTemplate() {
    final t =
        ref.read(templateDetailProvider(widget.templateName)).valueOrNull;
    if (t == null) return;
    Navigator.of(context).push(
      MaterialPageRoute(
        builder: (_) => TemplateEditorScreen(existing: t),
      ),
    );
  }
}
