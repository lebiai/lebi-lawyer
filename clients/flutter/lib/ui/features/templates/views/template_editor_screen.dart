import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import 'package:hermes_app/data/models/template.dart';
import 'package:hermes_app/ui/features/templates/view_models/template_providers.dart';
import 'package:hermes_app/ui/theme/app_dimensions.dart';
import 'package:hermes_app/ui/features/connection/view_models/connection_providers.dart';

/// Create or edit a template.
///
/// When [existing] is provided, the form is pre‑filled for editing; otherwise
/// it starts blank for creating a new template.
class TemplateEditorScreen extends ConsumerStatefulWidget {
  const TemplateEditorScreen({super.key, this.existing});

  final TemplateItem? existing;

  @override
  ConsumerState<TemplateEditorScreen> createState() =>
      _TemplateEditorScreenState();
}

class _TemplateEditorScreenState extends ConsumerState<TemplateEditorScreen> {
  final _formKey = GlobalKey<FormState>();
  late final TextEditingController _nameCtrl;
  late final TextEditingController _descCtrl;
  late final TextEditingController _bodyCtrl;
  late final TextEditingController _tagsCtrl;
  late String _category;
  bool _saving = false;

  // Variables editor
  final _variables = <VariableDef>[];
  final _variableNameCtrl = TextEditingController();
  final _variableLabelCtrl = TextEditingController();
  final _variableOptsCtrl = TextEditingController();
  String _variableType = 'string';
  bool _variableRequired = false;

  @override
  void initState() {
    super.initState();
    final e = widget.existing;
    _nameCtrl = TextEditingController(text: e?.name ?? '');
    _descCtrl = TextEditingController(text: e?.description ?? '');
    _bodyCtrl = TextEditingController(text: e?.body ?? '');
    _tagsCtrl = TextEditingController(text: e?.tags.join(', ') ?? '');
    _category = e?.category ?? '';
    if (e != null) {
      _variables.addAll(e.variables);
    }
  }

  @override
  void dispose() {
    _nameCtrl.dispose();
    _descCtrl.dispose();
    _bodyCtrl.dispose();
    _tagsCtrl.dispose();
    _variableNameCtrl.dispose();
    _variableLabelCtrl.dispose();
    _variableOptsCtrl.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    final isEdit = widget.existing != null;

    return Scaffold(
      appBar: AppBar(
        title: Text(isEdit ? '编辑模板' : '新建模板'),
        actions: [
          TextButton(
            onPressed: _saving ? null : _save,
            child: _saving
                ? const SizedBox(
                    width: 16,
                    height: 16,
                    child: CircularProgressIndicator(strokeWidth: 2))
                : const Text('保存'),
          ),
        ],
      ),
      body: Form(
        key: _formKey,
        child: ListView(
          padding: const EdgeInsets.all(HermesSpacing.lg),
          children: [
            // Name
            TextFormField(
              controller: _nameCtrl,
              decoration: const InputDecoration(
                labelText: '模板名称 *',
                hintText: '如：周报、会议纪要',
                prefixIcon: Icon(Icons.title_outlined),
              ),
              validator: (v) =>
                  (v == null || v.trim().isEmpty) ? '请输入模板名称' : null,
            ),
            const SizedBox(height: HermesSpacing.md),

            // Category
            DropdownButtonFormField<String>(
              value: _category.isEmpty ? null : _category,
              decoration: const InputDecoration(
                labelText: '分类',
                prefixIcon: Icon(Icons.category_outlined),
              ),
              hint: const Text('选择分类…'),
              items: const [
                DropdownMenuItem(value: '周报', child: Text('周报')),
                DropdownMenuItem(value: '会议纪要', child: Text('会议纪要')),
                DropdownMenuItem(value: '文章', child: Text('文章')),
                DropdownMenuItem(value: '报告', child: Text('报告')),
                DropdownMenuItem(value: '备忘', child: Text('备忘')),
              ],
              onChanged: (v) => setState(() => _category = v ?? ''),
            ),
            const SizedBox(height: HermesSpacing.md),

            // Description
            TextFormField(
              controller: _descCtrl,
              maxLines: 2,
              decoration: const InputDecoration(
                labelText: '描述',
                hintText: '简要说明这个模板的用途',
                prefixIcon: Icon(Icons.description_outlined),
              ),
            ),
            const SizedBox(height: HermesSpacing.md),

            // Tags
            TextFormField(
              controller: _tagsCtrl,
              decoration: const InputDecoration(
                labelText: '标签',
                hintText: '用逗号分隔，如：技术,周报,团队',
                prefixIcon: Icon(Icons.label_outline),
              ),
            ),
            const SizedBox(height: HermesSpacing.lg),

            // ---- Variables section ----
            Text('变量定义',
                style: TextStyle(
                    fontSize: 14,
                    fontWeight: FontWeight.w600,
                    color: scheme.onSurface)),
            const SizedBox(height: HermesSpacing.sm),
            if (_variables.isNotEmpty) ...[
              ..._variables.asMap().entries.map((e) => _buildVariableChip(
                  e.value, e.key, scheme)),
              const SizedBox(height: HermesSpacing.sm),
            ],
            // Add variable form
            Container(
              padding: const EdgeInsets.all(HermesSpacing.md),
              decoration: BoxDecoration(
                color: scheme.surfaceContainerHighest.withValues(alpha: 0.3),
                borderRadius: BorderRadius.circular(HermesRadius.md),
                border: Border.all(color: scheme.outlineVariant),
              ),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  const Text('添加变量', style: TextStyle(fontSize: 13)),
                  const SizedBox(height: HermesSpacing.sm),
                  TextField(
                    controller: _variableNameCtrl,
                    decoration: const InputDecoration(
                      labelText: '变量名 *',
                      hintText: '如：author',
                      isDense: true,
                    ),
                  ),
                  const SizedBox(height: HermesSpacing.sm),
                  TextField(
                    controller: _variableLabelCtrl,
                    decoration: const InputDecoration(
                      labelText: '显示名称',
                      hintText: '如：作者',
                      isDense: true,
                    ),
                  ),
                  const SizedBox(height: HermesSpacing.sm),
                  DropdownButtonFormField<String>(
                    value: _variableType,
                    decoration: const InputDecoration(
                      labelText: '类型',
                      isDense: true,
                    ),
                    items: const [
                      DropdownMenuItem(
                          value: 'string', child: Text('文本')),
                      DropdownMenuItem(
                          value: 'select', child: Text('下拉选择')),
                      DropdownMenuItem(
                          value: 'markdown', child: Text('多行文本')),
                    ],
                    onChanged: (v) =>
                        setState(() => _variableType = v ?? 'string'),
                  ),
                  if (_variableType == 'select') ...[
                    const SizedBox(height: HermesSpacing.sm),
                    TextField(
                      controller: _variableOptsCtrl,
                      decoration: const InputDecoration(
                        labelText: '选项',
                        hintText: '用逗号分隔，如：技术部,产品部,市场部',
                        isDense: true,
                      ),
                    ),
                  ],
                  const SizedBox(height: HermesSpacing.sm),
                  Row(
                    children: [
                      Checkbox(
                        value: _variableRequired,
                        onChanged: (v) =>
                            setState(() => _variableRequired = v ?? false),
                      ),
                      const Text('必填', style: TextStyle(fontSize: 13)),
                    ],
                  ),
                  const SizedBox(height: HermesSpacing.sm),
                  SizedBox(
                    width: double.infinity,
                    child: OutlinedButton.icon(
                      icon: const Icon(Icons.add, size: 18),
                      label: const Text('添加变量'),
                      onPressed: _addVariable,
                    ),
                  ),
                ],
              ),
            ),

            const SizedBox(height: HermesSpacing.lg),

            // ---- Body section ----
            Text('模板内容（Markdown）',
                style: TextStyle(
                    fontSize: 14,
                    fontWeight: FontWeight.w600,
                    color: scheme.onSurface)),
            const SizedBox(height: HermesSpacing.sm),
            Text(
              '使用 {{variable_name}} 引用上面定义的变量。',
              style: TextStyle(fontSize: 12, color: scheme.onSurfaceVariant),
            ),
            const SizedBox(height: HermesSpacing.sm),
            TextFormField(
              controller: _bodyCtrl,
              maxLines: 15,
              decoration: InputDecoration(
                hintText: '# {{title}}\n\n作者：{{author}}\n\n## 工作内容\n\n- ...',
                border: OutlineInputBorder(
                  borderRadius: BorderRadius.circular(HermesRadius.md),
                ),
                contentPadding: const EdgeInsets.all(HermesSpacing.md),
              ),
              validator: (v) =>
                  (v == null || v.trim().isEmpty) ? '请输入模板内容' : null,
            ),

            const SizedBox(height: HermesSpacing.xxl),
          ],
        ),
      ),
    );
  }

  void _addVariable() {
    final name = _variableNameCtrl.text.trim();
    if (name.isEmpty) {
      ScaffoldMessenger.of(context).showSnackBar(
        const SnackBar(content: Text('请输入变量名')),
      );
      return;
    }
    if (_variables.any((v) => v.name == name)) {
      ScaffoldMessenger.of(context).showSnackBar(
        SnackBar(content: Text('变量 "$name" 已存在')),
      );
      return;
    }
    setState(() {
      _variables.add(VariableDef(
        name: name,
        label: _variableLabelCtrl.text.trim().isNotEmpty
            ? _variableLabelCtrl.text.trim()
            : name,
        varType: _variableType,
        required: _variableRequired,
        options: _variableType == 'select'
            ? _variableOptsCtrl.text
                .split(',')
                .map((s) => s.trim())
                .where((s) => s.isNotEmpty)
                .toList()
            : [],
      ));
      _variableNameCtrl.clear();
      _variableLabelCtrl.clear();
      _variableOptsCtrl.clear();
      _variableRequired = false;
    });
  }

  Widget _buildVariableChip(VariableDef v, int index, ColorScheme scheme) {
    return Container(
      width: double.infinity,
      margin: const EdgeInsets.only(bottom: 4),
      padding: const EdgeInsets.symmetric(
          horizontal: HermesSpacing.md, vertical: HermesSpacing.sm),
      decoration: BoxDecoration(
        color: scheme.surface,
        borderRadius: BorderRadius.circular(HermesRadius.sm),
        border: Border.all(color: scheme.outlineVariant),
      ),
      child: Row(
        children: [
          Icon(Icons.code, size: 16, color: scheme.primary),
          const SizedBox(width: HermesSpacing.sm),
          Expanded(
            child: Text(
              '{{${v.name}}}  ${v.label}  (${v.varType})${v.required ? ' *' : ''}',
              style: const TextStyle(fontSize: 13),
            ),
          ),
          IconButton(
            icon: Icon(Icons.delete_outline, size: 16, color: scheme.error),
            visualDensity: VisualDensity.compact,
            onPressed: () => setState(() => _variables.removeAt(index)),
          ),
        ],
      ),
    );
  }

  Future<void> _save() async {
    if (!_formKey.currentState!.validate()) return;
    final isEdit = widget.existing != null;
    setState(() => _saving = true);

    final tags = _tagsCtrl.text
        .split(',')
        .map((s) => s.trim())
        .where((s) => s.isNotEmpty)
        .toList();

    final template = TemplateItem(
      name: _nameCtrl.text.trim(),
      description: _descCtrl.text.trim(),
      category: _category,
      tags: tags,
      variables: _variables,
      body: _bodyCtrl.text.trim(),
    );

    try {
      if (isEdit) {
        // Delete old then create new — the server may not support PUT
        await ref.read(hermesClientProvider).deleteTemplate(
            widget.existing!.name);
      }
      await ref.read(hermesClientProvider).createTemplate(template);
      ref.invalidate(templateListProvider(const TemplateFilter()));
      if (context.mounted) {
        ScaffoldMessenger.of(context).showSnackBar(
          SnackBar(content: Text(isEdit ? '模板已更新' : '模板已创建')),
        );
        Navigator.of(context).pop();
      }
    } on Object catch (e) {
      if (context.mounted) {
        ScaffoldMessenger.of(context).showSnackBar(
          SnackBar(content: Text('保存失败: $e')),
        );
      }
    } finally {
      if (mounted) setState(() => _saving = false);
    }
  }
}
