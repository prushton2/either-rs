use proc_macro::{Group, Ident, TokenStream, TokenTree};

#[proc_macro_attribute]
pub fn gen_either(attr: TokenStream, item: TokenStream) -> TokenStream {

    let mut attributes: Vec<Vec<TokenTree>> = vec![];

    let mut slice_index = 0;
    for token in attr {
        if let TokenTree::Punct(punct) = &token && punct.to_string().as_str() == "," {
            slice_index += 1;
            continue;
        }

        while attributes.len() <= slice_index {
            attributes.push(vec![]);
        }

        attributes[slice_index].push(token);
    }

    let attributes = attributes.into_iter()
        .map(|e| e.into_iter().collect::<TokenStream>())
        .collect::<Vec<TokenStream>>();

    // println!("{:?}", attributes);

    let replace_symbol = attributes[0].to_string();
    let candidates = &attributes[1..];
    let mut functions: Vec<TokenStream> = vec![];
    
    for candidate in candidates {

        let sanitized_candidate = sanitize_type(&candidate.to_string());   
        let item = replace_ident(item.clone(), &replace_symbol, candidate);
        let item = extend_fn_name(item, &sanitized_candidate);

        functions.push(item.into_iter().collect());
    }

    let functions: TokenStream = functions
        .into_iter()
        .collect();


    functions
}

fn replace_ident(stream: TokenStream, from: &str, to: &TokenStream) -> TokenStream {

    let stream = stream
        .into_iter()
        .map(|e| e)
        .collect::<Vec<TokenTree>>();

    let mut new_stream: Vec<TokenTree> = vec![];

    for token in stream {
        match token {
            TokenTree::Ident(e) if e.to_string().as_str() == from => {
                new_stream.extend(to.clone().into_iter());
            },
            TokenTree::Group(e) => {
                new_stream.push(
                    TokenTree::Group(
                        Group::new(e.delimiter(), replace_ident(e.stream(), from, to))
                    )
                );
            }
            t => new_stream.push(t),
        }
    }

    new_stream.into_iter().collect()
}

fn extend_fn_name(stream: TokenStream, extension: &str) -> TokenStream {
    let mut stream = stream
        .into_iter()
        .map(|e| e)
        .collect::<Vec<TokenTree>>();

    for i in 1..stream.len() {
        let (left, right) = stream.split_at_mut(i);
        let prev = &mut left[i - 1];
        let next = &mut right[0];
        
        if  let TokenTree::Ident(_) = prev &&
            prev.to_string().as_str() == "fn" &&
            let TokenTree::Ident(function_name) = next {

            *function_name = Ident::new(format!("{}{}", function_name.to_string(), extension).as_str(), function_name.span())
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
        .replace(":", "colon_")
        .replace(" ", "")
}

#[proc_macro]
pub fn use_either(input: TokenStream) -> TokenStream {

    let span = input.clone().into_iter().nth(0).unwrap().span();

    let parameters = input
        .into_iter()
        .collect::<Vec<TokenTree>>();

    let mut function: Vec<TokenTree> = vec![];
    let mut fn_type: Vec<TokenTree> = vec![];
    let mut args: Vec<TokenTree> = vec![];

    let mut slice_index = 0;
    for parameter in parameters {
        if let TokenTree::Punct(punct) = &parameter && punct.to_string().as_str() == "," {
            slice_index += 1;
            continue;
        }

        match slice_index {
            0 => function.push(parameter),
            1 => fn_type.push(parameter),
            2 => args.push(parameter),
            _ => panic!("Too many parameters supplied to use_either")
        };
    }

    let function = function.into_iter().collect::<TokenStream>();
    let fn_type = fn_type.into_iter().collect::<TokenStream>();

    let function = TokenTree::Ident(
        Ident::new(
            format!("{}{}", 
                function.to_string(),
                sanitize_type(&fn_type.to_string())
            ).as_str(),
            span
        )
    );


    let mut output = vec![function];
    output.extend(args);

    output.into_iter().collect()
}