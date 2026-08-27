import 'package:flutter_riverpod/flutter_riverpod.dart';

import 'package:hermes_app/data/models/template.dart';
import 'package:hermes_app/ui/features/connection/view_models/connection_providers.dart';

/// Provides the list of templates, optionally filtered by [category] and
/// [keyword].
final templateListProvider = FutureProvider.autoDispose
    .family<List<TemplateItem>, TemplateFilter>((ref, filter) async {
  return ref.read(hermesClientProvider).listTemplates(
        category: filter.category?.isEmpty == true ? null : filter.category,
        keyword: filter.keyword?.isEmpty == true ? null : filter.keyword,
      );
});

/// Provides a single template by [name].
final templateDetailProvider =
    FutureProvider.autoDispose.family<TemplateItem, String>((ref, name) async {
  return ref.read(hermesClientProvider).getTemplate(name);
});

/// Filter parameters for the template list.
class TemplateFilter {
  const TemplateFilter({this.category, this.keyword});
  final String? category;
  final String? keyword;

  @override
  bool operator ==(Object o) =>
      o is TemplateFilter && o.category == category && o.keyword == keyword;

  @override
  int get hashCode => Object.hash(category, keyword);
}

/// Currently selected category filter.
final templateCategoryProvider = StateProvider<String>((ref) => '');

/// Currently typed search keyword.
final templateKeywordProvider = StateProvider<String>((ref) => '');
