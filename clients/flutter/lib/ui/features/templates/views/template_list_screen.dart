import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import 'package:hermes_app/data/models/template.dart';
import 'package:hermes_app/ui/features/templates/view_models/template_providers.dart';
import 'package:hermes_app/ui/features/templates/views/template_detail_screen.dart';
import 'package:hermes_app/ui/features/templates/views/template_editor_screen.dart';
import 'package:hermes_app/ui/features/templates/widgets/template_card.dart';
import 'package:hermes_app/ui/theme/app_dimensions.dart';
import 'package:hermes_app/ui/features/connection/view_models/connection_providers.dart';

/// Template library screen with category tabs, search, and create FAB.
class TemplateListScreen extends ConsumerWidget {
  const TemplateListScreen({super.key});

  static const _categories = ['全部', '周报', '会议纪要', '文章', '报告', '备忘'];

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final category = ref.watch(templateCategoryProvider);
    final keyword = ref.watch(templateKeywordProvider);
    final filter = TemplateFilter(
      category: category == '全部' || category.isEmpty ? null : category,
      keyword: keyword.isEmpty ? null : keyword,
    );
    final templates = ref.watch(templateListProvider(filter));
    final scheme = Theme.of(context).colorScheme;

    return Scaffold(
      appBar: AppBar(
        title: const Text('模板库'),
        actions: [
          IconButton(
            icon: const Icon(Icons.add),
            tooltip: '新建模板',
            onPressed: () => _createTemplate(context),
          ),
        ],
      ),
      body: Column(
        children: [
          // Category tabs
          Container(
            width: double.infinity,
            padding: const EdgeInsets.symmetric(vertical: HermesSpacing.sm),
            decoration: BoxDecoration(
              border: Border(
                  bottom: BorderSide(color: scheme.outlineVariant, width: 0.5)),
            ),
            child: SingleChildScrollView(
              scrollDirection: Axis.horizontal,
              padding: const EdgeInsets.symmetric(horizontal: HermesSpacing.md),
              child: Row(
                children: _categories
                    .map((c) => _CategoryChip(
                          label: c,
                          selected:
                              (category == c) || (category.isEmpty && c == '全部'),
                          onTap: () {
                            ref
                                .read(templateCategoryProvider.notifier)
                                .state = c == '全部' ? '' : c;
                          },
                        ))
                    .toList(),
              ),
            ),
          ),
          // Body
          Expanded(
            child: templates.when(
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
                        Icon(Icons.auto_stories_outlined,
                            size: 48,
                            color: scheme.onSurfaceVariant
                                .withValues(alpha: 0.3)),
                        const SizedBox(height: HermesSpacing.md),
                        Text('暂无模板',
                            style: TextStyle(
                                color: scheme.onSurfaceVariant)),
                        const SizedBox(height: HermesSpacing.sm),
                        TextButton.icon(
                          icon: const Icon(Icons.add, size: 18),
                          label: const Text('创建第一个模板'),
                          onPressed: () => _createTemplate(context),
                        ),
                      ],
                    ),
                  );
                }
                return RefreshIndicator(
                  onRefresh: () async {
                    ref.invalidate(templateListProvider(filter));
                  },
                  child: ListView.builder(
                    padding: const EdgeInsets.all(HermesSpacing.md),
                    itemCount: list.length,
                    itemBuilder: (ctx, i) {
                      final t = list[i];
                      return Padding(
                        padding: const EdgeInsets.only(bottom: HermesSpacing.md),
                        child: TemplateCard(
                          template: t,
                          onTap: () => _openDetail(context, t.name),
                          onDelete: () => _deleteTemplate(context, ref, t),
                        ),
                      );
                    },
                  ),
                );
              },
            ),
          ),
        ],
      ),
    );
  }

  void _openDetail(BuildContext context, String name) {
    Navigator.of(context).push(
      MaterialPageRoute(
        builder: (_) => TemplateDetailScreen(templateName: name),
      ),
    );
  }

  void _createTemplate(BuildContext context) {
    Navigator.of(context).push(
      MaterialPageRoute(
        builder: (_) => const TemplateEditorScreen(),
      ),
    );
  }

  Future<void> _deleteTemplate(
      BuildContext context, WidgetRef ref, TemplateItem t) async {
    final confirmed = await showDialog<bool>(
      context: context,
      builder: (ctx) => AlertDialog(
        title: const Text('删除模板'),
        content: Text('确定要删除模板「${t.name}」吗？'),
        actions: [
          TextButton(
              onPressed: () => Navigator.pop(ctx, false),
              child: const Text('取消')),
          FilledButton(
            onPressed: () => Navigator.pop(ctx, true),
            style: FilledButton.styleFrom(
                backgroundColor: Theme.of(ctx).colorScheme.error),
            child: const Text('删除'),
          ),
        ],
      ),
    );
    if (confirmed != true || !context.mounted) return;
    try {
      await ref.read(hermesClientProvider).deleteTemplate(t.name);
      ref.invalidate(templateListProvider(
        TemplateFilter(
          category: ref.read(templateCategoryProvider),
          keyword: ref.read(templateKeywordProvider),
        ),
      ));
      if (context.mounted) {
        ScaffoldMessenger.of(context).showSnackBar(
          SnackBar(content: Text('「${t.name}」已删除')),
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
}

class _CategoryChip extends StatelessWidget {
  const _CategoryChip({
    required this.label,
    required this.selected,
    required this.onTap,
  });

  final String label;
  final bool selected;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    return Padding(
      padding: const EdgeInsets.only(right: HermesSpacing.sm),
      child: Material(
        color: selected ? scheme.primaryContainer : Colors.transparent,
        borderRadius: BorderRadius.circular(HermesRadius.pill),
        child: InkWell(
          borderRadius: BorderRadius.circular(HermesRadius.pill),
          onTap: onTap,
          child: Padding(
            padding: const EdgeInsets.symmetric(
                horizontal: HermesSpacing.md, vertical: HermesSpacing.sm),
            child: Text(
              label,
              style: TextStyle(
                fontSize: 13,
                fontWeight: selected ? FontWeight.w600 : FontWeight.w400,
                color: selected
                    ? scheme.onPrimaryContainer
                    : scheme.onSurfaceVariant,
              ),
            ),
          ),
        ),
      ),
    );
  }
}
