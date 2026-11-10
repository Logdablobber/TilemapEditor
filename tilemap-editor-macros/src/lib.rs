use proc_macro::TokenStream;
use quote::{ format_ident, quote };
use syn::{ Data, DeriveInput, Field, GenericArgument, Ident, LitStr, PathArguments, Type, TypePath };
use darling::{ FromMeta, FromDeriveInput };

#[proc_macro_derive(HasProperties, attributes(groups, property))]
pub fn has_properties_derive(input: TokenStream) -> TokenStream {
    let ast = syn::parse(input).unwrap();

    impl_has_properties(&ast)
}

#[derive(FromDeriveInput, Clone)]
#[darling(attributes(groups), supports(struct_named))]
struct GroupsArgs {
    #[darling(multiple, rename = "group")]
    pub groups: Vec<GroupDef>,
}

#[derive(FromMeta, Clone)]
struct GroupDef {
    name: String,
    on_modified: syn::Ident,
    on_group_toggled: syn::Ident,
    toggle_bool: syn::Ident,
}

struct TempPropertyGroup {
    name: String,
    modified_message: syn::Ident,
    group_opened_message: syn::Ident,
    toggle_bool: syn::Ident,
    toggle_bool_exists: bool,
    properties: Vec<TempProperty>,
}

struct TempProperty {
    name: String,
    property_type: Type,
    variable: Ident,
    readonly: bool,
}

fn impl_has_properties(ast: &DeriveInput) -> TokenStream {
    let args = match GroupsArgs::from_derive_input(ast) {
        Ok(v) => v,
        Err(e) => {
            return TokenStream::from(e.write_errors());
        }
    };

    let GroupsArgs { groups } = args;

    let mut property_groups = groups
        .into_iter()
        .map(|group_def| {
            TempPropertyGroup {
                name: group_def.name,
                modified_message: group_def.on_modified,
                group_opened_message: group_def.on_group_toggled,
                toggle_bool: group_def.toggle_bool,
                toggle_bool_exists: false,
                properties: vec![],
            }
        })
        .collect::<Vec<_>>();

    if let Data::Struct(syn::DataStruct { fields, .. }) = &ast.data {
        let mut id = None;

        for field in fields {
            if field.ident.as_ref().is_some_and(|id| id == "id") {
                if id.is_some() {
                    panic!("There can only be 1 id!");
                }

                id = field.ident.clone();
                continue;
            }

            for group in &mut property_groups {
                if field.ident.clone().is_some_and(|ident| ident == group.toggle_bool) {
                    group.toggle_bool_exists = true;
                }
            }

            let mut is_property = false;
            let mut name = None;
            let mut skip = false;
            let mut readonly = false;
            let mut group_name = None;

            for attr in &field.attrs {
                if attr.path().is_ident("property") {
                    is_property = true;

                    let _ = attr.parse_nested_meta(|meta| {
                        // TODO: make sure you can't have duplicate arguments
                        if meta.path.is_ident("rename") {
                            let lit: LitStr = meta.value()?.parse()?;
                            name = Some(lit.value());
                            return Ok(());
                        } else if meta.path.is_ident("skip") {
                            skip = true;
                            return Ok(());
                        } else if meta.path.is_ident("group") {
                            let lit: LitStr = meta.value()?.parse()?;
                            group_name = Some(lit.value());
                            return Ok(());
                        } else if meta.path.is_ident("id") {
                            if id.is_some() {
                                panic!("There can only be 1 id");
                            }

                            id = field.ident.clone();
                            skip = true;
                            return Ok(());
                        } else if meta.path.is_ident("readonly") {
                            readonly = true;
                            return Ok(());
                        }

                        Err(meta.error("unknown property in property"))
                    });

                    break;
                }
            }

            if skip || !is_property {
                continue;
            }

            if group_name.is_none() {
                panic!("Property missing group");
            }

            if name.is_none() {
                name = Some(field.ident.clone().unwrap().to_string());
            }

            if
                let Some(group) = property_groups
                    .iter_mut()
                    .find(|group| group.name == group_name.clone().unwrap())
            {
                group.properties.push(TempProperty {
                    name: name.unwrap(),
                    property_type: field.clone().ty,
                    variable: field.ident.clone().unwrap(),
                    readonly: readonly,
                });
            }
        }

        let group_len = property_groups.len();

        let mut get_properties = quote! {
			let mut property_groups = Vec::with_capacity(#group_len);
		};

        for group in &property_groups {
            if !group.toggle_bool_exists {
                panic!(
                    "Field '{}' does not exist but was listed as a toggle-bool",
                    group.toggle_bool
                );
            }

            let group_name = format_ident!("\"{}\"", &group.name);
            let id_varname = if let Some(ref id) = id {
                format_ident!("self.{}.clone()", id)
            } else {
                Ident::from_string("id").unwrap()
            };
            let toggle_bool = format_ident!("self.{}", &group.toggle_bool);
            let on_modified = format_ident!("Self::{}", &group.modified_message);
            let on_group_toggled = format_ident!("Self::{}", &group.group_opened_message);

            let property_len = group.properties.len();

            // list properties
            let mut property_defs =
                quote! {
				let mut properties = Vec::with_capacity(#property_len);
			};
            for property in &group.properties {
                let property_name = format_ident!("\"{}\"", &property.name);

                let property_value = match &property.property_type {
                    Type::Path(tp) => {
                        let segments = &tp.path.segments;
                        let last_segment = segments.last().unwrap();
                        let last_ident = &last_segment.ident;
                        let arguments = &last_segment.arguments;

                        if last_ident == "bool" {
                            format_ident!(
                                "PropertyType::Bool(self.{}.to_string())",
                                &property.variable
                            )
                        } else if last_ident == "i32" {
                            format_ident!(
                                "PropertyType::Int(self.{}.to_string())",
                                &property.variable
                            )
                        } else if last_ident == "u32" {
                            format_ident!(
                                "PropertyType::Uint(self.{}.to_string())",
                                &property.variable
                            )
                        } else if last_ident == "f32" {
                            format_ident!(
                                "PropertyType::Float(self.{}.to_string())",
                                &property.variable
                            )
                        } else if last_ident == "String" || last_ident == "&str" {
                            format_ident!(
                                "PropertyType::String(self.{}.to_string())",
                                &property.variable
                            )
                        } else if last_ident == "Point" {
                            format_ident!(
                                "PropertyType::Point(self.{}.x.to_string(), self.{}.y.to_string())",
                                &property.variable,
                                &property.variable
                            )
                        } else if last_ident == "Size" {
                            format_ident!(
                                "PropertyType::Size(self.{}.width.to_string(), self.{}.height.to_string())",
                                &property.variable,
                                &property.variable
                            )
                        } else if
                            last_ident == "Option" &&
                            let PathArguments::AngleBracketed(args) = arguments &&
							args.args[0] == GenericArgument::Type(Type::Path(TypePath::from_string("PathBuf").unwrap()))
                        {
							format_ident!(
								"PropertyType::File(self.{}.clone(), {})", &property.variable, ""
							)
                        } else {
                            todo!("Type not implemented '{}'", last_ident);
                        }
						// TODO: Add image type
                    }
                    _ => {
                        panic!("Unrecognized type for variable '{}'", &property.variable);
                    }
                };

                let can_edit = format_ident!("{}", !property.readonly);

                property_defs.extend(
                    quote! {
						properties.push(Property::new(
							#property_name,
							#property_value,
							#can_edit
						))
					}
                );
            }

            // return the list of properties
            property_defs.extend(quote! {
					properties
				});

            get_properties.extend(
                quote! {
					property_groups.push(PropertyGroup::new(
						#group_name,
						#id_varname,
						#toggle_bool,
						{
							#property_defs
						},
						#on_modified,
						#on_group_toggled
					))
				}
            );
        }

        let id_varname = if id.is_none() {
            quote! { id }
        } else {
            quote! { _id }
        };

        let name = &ast.ident;
        let mut generated =
            quote! {
			impl HasProperties for #name {
				fn get_properties(&self, #id_varname: Option<ID>) -> Vec<PropertyGroup> {
					#get_properties
				}
			}
		};

        return generated.into();
    } else {
        unimplemented!();
    }
}
