import 'package:flutter/foundation.dart';

/// Mirrors `hermes_server::routes::templates::TemplateItem`.
@immutable
class TemplateItem {
  const TemplateItem({
    required this.name,
    required this.description,
    required this.category,
    required this.tags,
    required this.variables,
    required this.body,
  });

  final String name;
  final String description;
  final String category;
  final List<String> tags;
  final List<VariableDef> variables;
  final String body;

  factory TemplateItem.fromJson(Map<String, dynamic> j) => TemplateItem(
        name: j['name'] as String? ?? '',
        description: j['description'] as String? ?? '',
        category: j['category'] as String? ?? '',
        tags: (j['tags'] as List?)?.cast<String>() ?? [],
        variables: (j['variables'] as List?)
                ?.map((v) => VariableDef.fromJson(v as Map<String, dynamic>))
                .toList() ??
            [],
        body: j['body'] as String? ?? '',
      );

  Map<String, dynamic> toJson() => {
        'name': name,
        'description': description,
        'category': category,
        'tags': tags,
        'variables': variables.map((v) => v.toJson()).toList(),
        'body': body,
      };
}

/// Mirrors `hermes_server::routes::templates::VariableItem`.
@immutable
class VariableDef {
  const VariableDef({
    required this.name,
    required this.label,
    required this.varType,
    this.required = false,
    this.defaultValue,
    this.options = const [],
    this.description,
  });

  final String name;
  final String label;
  final String varType; // "string" | "select" | "markdown"
  final bool required;
  final String? defaultValue;
  final List<String> options;
  final String? description;

  factory VariableDef.fromJson(Map<String, dynamic> j) => VariableDef(
        name: j['name'] as String? ?? '',
        label: j['label'] as String? ?? '',
        varType: j['varType'] as String? ?? 'string',
        required: j['required'] as bool? ?? false,
        defaultValue: j['default'] as String?,
        options: (j['options'] as List?)?.cast<String>() ?? [],
        description: j['description'] as String?,
      );

  Map<String, dynamic> toJson() => {
        'name': name,
        'label': label,
        'type': varType,
        'required': required,
        if (defaultValue != null) 'default': defaultValue,
        if (options.isNotEmpty) 'options': options,
        if (description != null) 'description': description,
      };
}

/// Mirrors `hermes_server::routes::templates::RenderResult`.
@immutable
class RenderResult {
  const RenderResult({
    required this.body,
    required this.warnings,
  });

  final String body;
  final List<String> warnings;

  factory RenderResult.fromJson(Map<String, dynamic> j) => RenderResult(
        body: j['body'] as String? ?? '',
        warnings: (j['warnings'] as List?)?.cast<String>() ?? [],
      );
}

/// Mirrors the export endpoint response.
@immutable
class ExportResult {
  const ExportResult({
    required this.path,
    required this.name,
    required this.warnings,
  });

  final String path;
  final String name;
  final List<String> warnings;

  factory ExportResult.fromJson(Map<String, dynamic> j) => ExportResult(
        path: j['path'] as String? ?? '',
        name: j['name'] as String? ?? '',
        warnings: (j['warnings'] as List?)?.cast<String>() ?? [],
      );
}
