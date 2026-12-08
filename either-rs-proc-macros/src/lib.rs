use proc_macro::{Group, Ident, TokenStream, TokenTree};

#[proc_macro_attribute]
pub fn gen_either(attr: TokenStream, item: TokenStream) -> TokenStream {
    let mut attributes: Vec<Vec<TokenTree>> = vec![];

    let mut slice_index = 0;
    for token in attr {
        if let TokenTree::Punct(punct) = &token
            && punct.to_string().as_str() == ","
        {
            slice_index += 1;
            continue;
        }

        while attributes.len() <= slice_index {
            attributes.push(vec![]);
        }

        attributes[slice_index].push(token);
    }

    let attributes = attributes
        .into_iter()
        .map(|e| e.into_iter().collect::<TokenStream>())
        .collect::<Vec<TokenStream>>();

    let replace_symbol = attributes[0].to_string();
    let candidates = &attributes[1..];
    let mut functions: Vec<TokenStream> = vec![];

    for candidate in candidates {
        let sanitized_candidate = sanitize_type(&candidate.to_string());

        let lifetimes = get_lifetimes(candidate.clone());
        
        let item = replace_ident(item.clone(), &replace_symbol, candidate);
        let item = extend_fn_name(item, &sanitized_candidate);
        let item = insert_lifetimes(item, &lifetimes);

        functions.push(item.into_iter().collect());
    }

    let functions: TokenStream = functions.into_iter().collect();

    functions
}

fn get_lifetimes(candidate: TokenStream) -> Vec<String> {
    let mut lifetimes = vec![];

    let candidate_tokens = candidate
        .into_iter()
        .collect::<Vec<TokenTree>>();

    if candidate_tokens.len() <= 3 {
        return vec![];
    }
    
    for i in 0..candidate_tokens.len()-2 {
        if  let TokenTree::Punct(ampersand) = &candidate_tokens[i]   && ampersand.to_string() == "&" &&
            let TokenTree::Punct(tick)      = &candidate_tokens[i+1] && tick.to_string() == "\'" &&
            let TokenTree::Ident(lifetime)  = &candidate_tokens[i+2] && (lifetime.to_string() != "static" && lifetime.to_string() != "_") {
            
            lifetimes.push(lifetime.to_string());
        }
    }
    
    lifetimes.sort();
    lifetimes.dedup();
    lifetimes
}

fn insert_lifetimes(stream: TokenStream, lifetimes: &Vec<String>) -> TokenStream {
    let mut tokens: Vec<TokenTree> = stream.into_iter().collect();

    if lifetimes.is_empty() {
        return tokens.into_iter().collect();
    }

    // find the function name: the ident right after `fn`
    let Some(name_idx) = tokens.windows(2).position(|w| {
        matches!(&w[0], TokenTree::Ident(i) if i.to_string() == "fn")
            && matches!(&w[1], TokenTree::Ident(_))
    }) else {
        return tokens.into_iter().collect();
    };
    let name_idx = name_idx + 1;

    let has_generics = matches!(tokens.get(name_idx + 1), Some(TokenTree::Punct(p)) if p.as_char() == '<');

    // skip lifetimes the function already declares, e.g. `fn append<'a>`
    let declared = if has_generics {
        declared_lifetimes(&tokens[name_idx + 1..])
    } else {
        vec![]
    };

    let new_lifetimes = lifetimes
        .iter()
        .filter(|l| !declared.contains(l))
        .map(|l| format!("'{l}"))
        .collect::<Vec<String>>();

    if new_lifetimes.is_empty() {
        return tokens.into_iter().collect();
    }

    let new_lifetimes = new_lifetimes.join(", ");

    let (at, insert) = if has_generics {
        (name_idx + 2, format!("{new_lifetimes},")) // fn foo<'b, 'a, U>
    } else {
        (name_idx + 1, format!("<{new_lifetimes}>")) // fn foo<'a>
    };

    tokens.splice(at..at, insert.parse::<TokenStream>().unwrap());
    tokens.into_iter().collect()
}

// Lifetimes declared by a generic list starting at its `<`: `<'a, 'b: 'a, T: 'c>` -> ["a", "b"]
fn declared_lifetimes(generics: &[TokenTree]) -> Vec<String> {
    let mut declared = vec![];
    let mut depth = 0;
    let mut prev: Option<char> = None;

    for (i, token) in generics.iter().enumerate() {
        let TokenTree::Punct(punct) = token else {
            prev = None;
            continue;
        };

        match punct.as_char() {
            '<' => depth += 1,
            // ignore the `>` in `->`, e.g. `F: Fn() -> T`
            '>' if prev != Some('-') => {
                depth -= 1;
                if depth == 0 {
                    break;
                }
            }
            // a declaration is a lifetime directly after the opening `<` or a top-level `,`
            '\'' if depth == 1 && matches!(prev, Some('<' | ',')) => {
                if let Some(TokenTree::Ident(name)) = generics.get(i + 1) {
                    declared.push(name.to_string());
                }
            }
            _ => {}
        }

        prev = Some(punct.as_char());
    }

    declared
}

fn replace_ident(stream: TokenStream, from: &str, to: &TokenStream) -> TokenStream {
    let stream = stream.into_iter().collect::<Vec<TokenTree>>();
    let mut new_stream: Vec<TokenTree> = vec![];

    for token in stream {
        match token {
            TokenTree::Ident(e) if e.to_string().as_str() == from => {
                new_stream.extend(to.clone());
            }
            TokenTree::Group(e) => {
                new_stream.push(TokenTree::Group(Group::new(
                    e.delimiter(),
                    replace_ident(e.stream(), from, to),
                )));
            }
            t => new_stream.push(t),
        }
    }

    new_stream.into_iter().collect()
}

fn extend_fn_name(stream: TokenStream, extension: &str) -> TokenStream {
    let mut stream = stream.into_iter().collect::<Vec<TokenTree>>();

    for i in 1..stream.len() {
        let (left, right) = stream.split_at_mut(i);
        let prev = &mut left[i - 1];
        let next = &mut right[0];

        if let TokenTree::Ident(_) = prev
            && prev.to_string().as_str() == "fn"
            && let TokenTree::Ident(function_name) = next
        {
            *function_name = Ident::new(
                format!("{}{}", function_name, extension).as_str(),
                function_name.span(),
            )
        }
    }
    stream.into_iter().collect()
}

fn sanitize_type(name: &str) -> String {
    String::from(name)
        .to_ascii_lowercase()
        .replace("&", "ampersand_")
        .replace("<", "lt_")
        .replace(">", "gt_")
        .replace("+", "plus_")
        .replace("-", "minus_")
        .replace(":", "colon_")
        .replace("[", "lb_")
        .replace("]", "rb_")
        .replace("'", "tick_")
        .replace(" ", "")
}

#[proc_macro]
pub fn use_either(input: TokenStream) -> TokenStream {
    let span = input.clone().into_iter().next().unwrap().span();

    let parameters = input.into_iter().collect::<Vec<TokenTree>>();

    let mut function: Vec<TokenTree> = vec![];
    let mut fn_type: Vec<TokenTree> = vec![];
    let mut args: Vec<TokenTree> = vec![];

    let mut slice_index = 0;
    for parameter in parameters {
        if let TokenTree::Punct(punct) = &parameter
            && punct.to_string().as_str() == ","
        {
            slice_index += 1;
            continue;
        }

        match slice_index {
            0 => function.push(parameter),
            1 => fn_type.push(parameter),
            2 => args.push(parameter),
            _ => panic!("Too many parameters supplied to use_either"),
        };
    }

    let function = function.into_iter().collect::<TokenStream>();
    let fn_type = fn_type.into_iter().collect::<TokenStream>();

    let function = TokenTree::Ident(Ident::new(
        format!("{}{}", function, sanitize_type(&fn_type.to_string())).as_str(),
        span,
    ));

    let mut output = vec![function];
    output.extend(args);

    output.into_iter().collect()
}
