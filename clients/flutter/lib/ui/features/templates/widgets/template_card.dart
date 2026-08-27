import 'package:flutter/material.dart';

import 'package:hermes_app/data/models/template.dart';
import 'package:hermes_app/ui/theme/app_dimensions.dart';

/// Card displaying a template summary (name, description, category chip,
/// tags).
class TemplateCard extends StatelessWidget {
  const TemplateCard({
    super.key,
    required this.template,
    required this.onTap,
    this.onDelete,
  });

  final TemplateItem template;
  final VoidCallback onTap;
  final VoidCallback? onDelete;

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    final tt = Theme.of(context).textTheme;

    return Card(
      elevation: 0,
      shape: RoundedRectangleBorder(
        borderRadius: BorderRadius.circular(HermesRadius.lg),
        side: BorderSide(color: scheme.outlineVariant),
      ),
      clipBehavior: Clip.antiAlias,
      child: InkWell(
        onTap: onTap,
        child: Padding(
          padding: const EdgeInsets.all(HermesSpacing.md),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              // Top row: icon + name
              Row(
                children: [
                  Container(
                    width: 36,
                    height: 36,
                    decoration: BoxDecoration(
                      color: scheme.primaryContainer,
                      borderRadius: BorderRadius.circular(HermesRadius.sm),
                    ),
                    child: Icon(
                      _categoryIcon(template.category),
                      size: 18,
                      color: scheme.onPrimaryContainer,
                    ),
                  ),
                  const SizedBox(width: HermesSpacing.md),
                  Expanded(
                    child: Text(
                      template.name,
                      maxLines: 1,
                      overflow: TextOverflow.ellipsis,
                      style:
                          tt.titleSmall?.copyWith(fontWeight: FontWeight.w600),
                    ),
                  ),
                  if (onDelete != null)
                    IconButton(
                      icon: const Icon(Icons.delete_outline, size: 18),
                      visualDensity: VisualDensity.compact,
                      tooltip: '删除模板',
                      onPressed: onDelete,
                    ),
                ],
              ),
              const SizedBox(height: HermesSpacing.sm),
              // Description
              Text(
                template.description.isNotEmpty
                    ? template.description
                    : '暂无描述',
                maxLines: 2,
                overflow: TextOverflow.ellipsis,
                style: tt.bodySmall?.copyWith(
                  color: template.description.isNotEmpty
                      ? scheme.onSurfaceVariant
                      : scheme.onSurfaceVariant.withValues(alpha: 0.5),
                ),
              ),
              const SizedBox(height: HermesSpacing.sm),
              // Bottom row: category chip + tags
              Row(
                children: [
                  Container(
                    padding: const EdgeInsets.symmetric(
                        horizontal: 8, vertical: 2),
                    decoration: BoxDecoration(
                      color: scheme.secondaryContainer,
                      borderRadius: BorderRadius.circular(HermesRadius.pill),
                    ),
                    child: Text(
                      _categoryLabel(template.category),
                      style: TextStyle(
                          fontSize: 11, color: scheme.onSecondaryContainer),
                    ),
                  ),
                  if (template.tags.isNotEmpty) ...[
                    const SizedBox(width: HermesSpacing.sm),
                    Expanded(
                      child: Text(
                        template.tags.join(' · '),
                        maxLines: 1,
                        overflow: TextOverflow.ellipsis,
                        style: TextStyle(
                            fontSize: 11, color: scheme.onSurfaceVariant),
                      ),
                    ),
                  ],
                ],
              ),
            ],
          ),
        ),
      ),
    );
  }

  IconData _categoryIcon(String cat) {
    switch (cat) {
      case '文章':
        return Icons.article_outlined;
      case '报告':
        return Icons.assessment_outlined;
      case '备忘':
        return Icons.note_alt_outlined;
      case '周报':
        return Icons.calendar_view_week_outlined;
      case '会议纪要':
        return Icons.meeting_room_outlined;
      default:
        return Icons.description_outlined;
    }
  }

  String _categoryLabel(String cat) {
    return cat.isNotEmpty ? cat : '通用';
  }
}
