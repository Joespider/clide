use std::env;
use std::process::Command;


static mut DEBUG_1: bool = false;
static mut DEBUG_2: bool = false;
static mut DEBUG_3: bool = false;

const SHELL_VERSION: &str = "0.1.46";

fn get_os() -> String
{
	return env::consts::OS.to_string();
}

fn the_help(the_type: &str)
{
	let mut new_the_type: String = the_type.to_string();

	if is_in(&new_the_type,":")
	{
		new_the_type = after_split(&new_the_type,":");
	}

	if new_the_type == "class"
	{
		println!("{{Purpose}}");
		println!("This is the generate a class for Rust using nested elements");
		println!("");
		println!("{{Elements}}");
		println!("{{class}}<name>:<param>\twhere \"<name>\" is the name of your class and <params> are the parameters for the class constructor");
		println!("[]-<elements>\t\twhere, this called right after the class called, populates the class constructor");
		println!("{{c}}-[]<name>:<params>\twhere \"<name>\" is the name of the class, for additional constructors");
		println!("{{c}}-<element>\t\twhere \"<element>\" are to be called from class");
		println!("");
		println!("{{Usage}}");
		println!("{{class}}<name> {{c}}-<element>");
		println!("{{class}}<name>:<params> []-<constructor> {{c}}-<element>");
		println!("");
		println!("{{EXAMPLE}}");
		example("{class}clock []-equals(hr):0 []-equals(min):0 []-equals(date):\"00/00/0000\" []-[print]:\"ClockStarted\" []-el {c}-[]clock:(int)one,(int)two,(String)three []-equals(hr):one []-equals(min):two []-equals(date):three []-[print]:\"ClockStarted\" []-el {c}-var(protected):(bool)reset {c}-var(private):(int)hr {c}-var(private):(int)min {c}-var(private):(String)date {c}-nl {c}-[]Hr:(int)number []-equals((int)value):number []-if:number<25 +-equals(hr):Value {c}-nl {c}-[int-value]Hr: []-(int)value:()hr []-el {c}-nl {c}-[]Min:(int)number []-equals((int)value):number []-if:number<61 +-equals(min):Value {c}-nl {c}-[int-value]Min: []-equals((int)value):min {c}-nl {c}-[]Date:(String)TheDate []-equals((String)value):TheDate []-if:TheDate!=\"0/0/0000\" +-equals(date):Value {c}-nl {c}-[String-value]Date: []-equals((String)value):date {c}-nl");
	}
	else if new_the_type == "struct"
	{
		println!("(<type>)<name>");
		println!("");
		example("{struct}clock {s}-(int)time {s}-el {s}-(String)date {s}-el");
	}
	else if new_the_type == "method"
	{
		println!("[<data>]<name>:<parameters>");
		println!("[<data>-<return>]<name>:<parameters>");
		println!("");
		example("[String-Type]FoodAndDrink:(String)Food []-if:Food!=\"\" +->if:[IsDrink]:drink==true +-(Type):\"Drink\" +-el +->>if:[IsNotEmpty]:Food +-[Drink]:Food +-el +->>>if:mood!=\"happy\" +-[print]:\"I am \"+mood +-el +->>>>if:mood==\"unhappy\" +-[ChearUp]:mood +-el +-[print]:\"I am \"+mood +-el <<<<-+-[ImHappy]: <<<<-+-el <<<-+-[Refill]: <<<-+-el <<-+-[Complete]: <<-+-el <<-+-[NewLine]: <<-+-el +->else-if:[IsFood]:Food==true +-(Type):\"Food\" +-el +->>while:[IsNotEmpty]:Food o-[Eat]:Food o-el o->>if:mood!=\"happy\" +-[print]:\"I am \"+mood +-el +->>>do-while:mood==\"unhappy\" o-[ChearUp]:mood o-el o-[print]:\"I am \"+mood o-el <<<<-+-[print]:\"I am \"+mood+\" now\" <<<<-+-el +->else +-(Type):\"Not Food or Drink\" +-el []-else +-(Type):\"Not Food or Drink\" +-el []-nl []-[print]:\"It works!!!\" []-el");
		example("[]clock []-(int)time:[start]: []-el []-nl []-if:here +-[stop]: +-el []-nl []-[begin]: []-el []-nl []-if: +-[end]: +-el []-else +-[reset]: +-el []-for: o-[count]: o-el");
	}
	else if new_the_type == "loop"
	{
		println!("<loop>:<condition>");
		println!("");
		println!("{{loop}}");
		println!("for:");
		println!("do-while:");
		println!("while:");
		println!("");
		println!("{{EXAMPLE}}");
		println!("");
		example("while:Type==\"String\"");
		example("do-while:Type==\"String\" o-[work]: o-el");
		example("while:true >if:[IsString]:drink==true [drink]: el >>if:drink==\"coke\" >>else nl >else-if:[IsInt]:drink==false nl >else >>if: nl >>else nl");
		example("while:true >if:[IsString]:drink==true >>if:drink==\"coke\" >>else nl >else-if:[IsInt]:drink==false nl >else >>if: >>nl >>else nl");
		example("while:Food!=\"\" o->if:[IsDrink]:drink==true +-(Type):\"Drink\" +-el +->>while:[IsNotEmpty]:Food o-[Drink]:Food o-el o->>>if:mood!=\"happy\" +-[print]:\"I am \"+mood +-el +->>>>do-while:mood==\"unhappy\" o-[ChearUp]:mood o-el o-[print]:\"I am \"+mood o-el <<<<-+-[print]:\"I am \"+mood+\" now\" <<<<-+-el o->else-if:[IsDrink]:drink==true +-()Type=\"Drink\" +-el +->>while:[IsNotEmpty]:Food o-[Drink]:Food o-el o->>>if:mood!=\"happy\" +-[print]:\"I am \"+mood +-el +->>>>do-while:mood==\"unhappy\" o-[ChearUp]:mood o-el o-[print]:\"I am \"+mood o-el <<<<-+-[print]:\"I am \"+mood+\" now\" <<<<-+-el o->else +-(Type):\"Not Food or Drink\" +-el");
	}
	else if new_the_type == "logic"
	{
		println!("<logic>:<condition>");
		println!("");
		println!("{{logic}}");
		println!("if:");
		println!("else-if:");
		println!("else");
		println!("");
		println!("{{EXAMPLE}}");
		println!("");
		example("if:Type==\"String\"");
		example("else-if:Type==\"String\"");
		example("else");
		example("if:true (String)drink:[Pop]:one,two el >if:[IsString]:drink==true [drink]: el >>if:drink==\"coke\" >>else nl >else-if:[IsInt]:drink==false nl >else >>if: nl >>else nl");
		example("if:true (String)drink:[Pop]:one,two el >if:[IsString]:drink==true >>if:drink==\"coke\" >>else nl >else-if:[IsInt]:drink==false nl >else >>if: nl >>else nl");
		example("if:Food!=\"\" +->if:[IsDrink]:drink==true +-(Type):\"Drink\" +-el +->>if:[IsNotEmpty]:Food +-[Drink]:Food +-el +->>>if:mood!=\"happy\" +-[print]:\"I am \"+mood +-el +->>>>if:mood==\"unhappy\" +-[ChearUp]:mood +-el +-[print]:\"I am \"+mood +-el <<<<-+-[ImHappy]: <<<<-+-el <<<-+-[Refill]: <<<-+-el <<-+-[Complete]: <<-+-el <<-+-[NewLine]: <<-+-el +->else-if:[IsFood]:Food==true +-(Type):\"Food\" +-el +->>while:[IsNotEmpty]:Food o-[Eat]:Food o-el o->>if:mood!=\"happy\" +-[print]:\"I am \"+mood +-el +->>>do-while:mood==\"unhappy\" o-[ChearUp]:mood o-el o-[print]:\"I am \"+mood o-el <<<<-+-[print]:\"I am \"+mood+\" now\" <<<<-+-el +->else +-(Type):\"Not Food or Drink\" +-el");
		example("switch:code case:1 +-(answer):\"Nope\" +-el default: +-(answer):\"nope\" +-el");
	}
	else if new_the_type == "var"
	{
		example("(Type):\"Not Food or Drink\" el");
		example("(std::string)name:\"\" el (int)point:0 el (std::string)james=\"James\" el (int)help el (help):0 el");
		example("(auto)drink:[Pop]:\"\" el");
		example("(v:string)messages:\"This is it\",\"and another one\" el");
	}
	else if new_the_type == "stmt"
	{
		println!("{}:<type>",new_the_type);
		println!("{}:endline\t\tPlace the \";\" at the end of the statement",new_the_type);
		println!("{}:newline\t\tPlace and empty line",new_the_type);
		println!("{}:method-<name>\tcall a method and the name of the method",new_the_type);
		example("(v:messages):\"here is another\" el");
		example("(v:messages[0]):\"here is another\" el");
	}
	else
	{
		println!("Components to Generate");
		println!("class\t\t:\t\"Create a class\"");
		println!("struct\t\t:\t\"Create a struct\"");
		println!("method\t\t:\t\"Create a method\"");
		println!("loop\t\t:\t\"Create a loop\"");
		println!("logic\t\t:\t\"Create a logic\"");
		println!("var\t\t:\t\"Create a variable\"");
		println!("stmt\t\t:\t\"Create a statment\"");
		println!(">\t\t:\t\"next loop/logic element is nested in previous loop/logic\"");
		println!("[]-<type>\t:\t\"assigne the next element to method content only\"");
		println!("+-<type>\t:\t\"assigne the next element to logic content only\"");
		println!("o-<type>\t:\t\"assigne the next element to loop content only\"");
		println!("<-<type>\t:\t\"assigne the next element to previous element\"");
		println!("<<-<type>\t:\t\"assigne the next element to 2 previous element\"");
		println!("");
		println!("help:<type>");
	}
}

/*
fn clear()
{
	shellExe("clear");
}
*/

fn get_cpl_version() -> String
{
	let mut the_version = String::new();
	let rustc_version = Command::new("rustc").arg("--version").output().expect("command failed to start");
	let cargo_version = Command::new("cargo").arg("--version").output().expect("command failed to start");
	
	if rustc_version.status.success() && cargo_version.status.success()
	{
		let rustc = String::from_utf8_lossy(&rustc_version.stdout).to_string();
		let cargo = String::from_utf8_lossy(&cargo_version.stdout).to_string();
		the_version.push_str(&rustc);
		the_version.push_str(" & ");
		the_version.push_str(&cargo);
		return the_version;
	}
	else
	{
		return String::from_utf8_lossy(&rustc_version.stderr).to_string();
	}
}
/*
fn rem_last_char(value: &str, length: u8) -> &str
{
	let mut chars = value.chars();
	let mut cnt = 0;
	if length >= 1
	{
		while cnt != length
		{
			chars.next_back();
			cnt += 1;
		}
	}
	else
	{
		chars.next_back();
	}

	return chars.as_str();
}
*/
fn is_in(str: &str, sub: &str) -> bool
{
	if str.contains(sub)
	{
		return true;
	}
	else
	{
		return false;
	}
}

fn starts_with(the_string: &str, start: &str) -> bool
{
	if the_string.starts_with(start)
	{
		return true;
	}
	else
	{
		return false;
	}
}

fn ends_with(str: &str, end: &str) -> bool
{
	if str.ends_with(end)
	{
		return true;
	}
	else
	{
		return false;
	}
}	

fn remove_tail(original: &str, end: &str) -> String
{
	if original.ends_with(end)
	{
		let mut new_str = String::from(original);
		new_str.truncate(new_str.len() - end.len());
		return new_str;
	}
	else
	{
		return original.to_string();
	}
}


fn raw_input(message: &str) -> String
{
	use std::io::{stdin,stdout,Write};
	let mut s=String::new();
	print!("{}",message);
	let _=stdout().flush();
	stdin().read_line(&mut s).expect("Did not enter a correct string");
	if let Some('\n')=s.chars().next_back() {
		s.pop();
	}
	if let Some('\r')=s.chars().next_back() {
		s.pop();
	}
	return s;
}

fn len_a(vec: &Vec<&str>) -> usize
{
	return vec.len();
}
/*
fn len(message: &str) -> u32
{
	let thesize = message.len().to_string();
	return thesize.parse().unwrap();
}
*/

fn is_even_number(number: i32) -> bool
{
	if number % 2 == 0
	{
		return true;
	}
	else
	{
		return false;
	}
}

fn quote_count(input: &str) -> i32
{
	let mut count: i32 = 0;

	for char in input.chars()
	{
		if char == '"'
		{
			count += 1;
		}
	}
	return count;
}

fn before_split(the_string: &str, split_at: &str) -> String
{
	let mut new_string = String::new();
	let end = the_string.len();
	let scount = the_string.matches(split_at).count();

	if end != 0 && scount != 0
	{
		for part in the_string.split(split_at)
		{
			new_string.push_str(&part.to_string());
			break;
		}
	}
	return new_string;
}

fn after_split(the_string: &str, split_at: &str) -> String
{
	let mut new_string = String::new();
	let end = the_string.len();
	let scount = the_string.matches(split_at).count();
	let mut count = 0;

	if end != 0 && scount != 0
	{
		for part in the_string.split(split_at)
		{
			if count == 1
			{
				new_string.push_str(&part.to_string());
			}
			else if count >= 1
			{
				new_string.push_str(&split_at);
				new_string.push_str(&part.to_string());
			}
			count += 1;
		}
	}
	return new_string;
}

fn join(the_str: &Vec<&str>, to_join: &str) -> String
{
	return the_str.join(to_join);
}

fn replace_all(message: &str, s_by: &str, j_by: &str) -> String
{
	let mut new_message = String::from("");
	let split_message: Vec<&str> = message.split(s_by).collect();
	for item in &split_message
	{
		if new_message == ""
		{
			new_message.push_str(item);
		}
		else
		{
			new_message.push_str(j_by);
			new_message.push_str(item);
		}
	}
	return new_message;
}


/*
	----[shell]----
*/


//This is an example of handling vecotors and arrays
//	<type>name:value
//
//if value is marked a method, this a vector
//	<int>list:[getInt]:()numbers
//if value is marked a static, this is an array
//	<int>list:()one,()two
//
//to assign a value
//	<list[0]>:4
//to get from value, seeing there is an index
//	<list[0]>:
//to append vectors
//	<list>:4

fn replace_tag(the_content: &str, the_tag: &str, all: bool) -> String
{
	let mut the_new_content = String::from("");
	let passed_content = the_content.to_string();

	if is_in(&passed_content," ") && starts_with(&passed_content, the_tag)
	{
		let mut remove = true;
		let mut new_content = String::new();
		let mut the_next: String;

		let all_items: Vec<&str> = passed_content.split(" ").collect();
		for item in &all_items
		{
			the_next = item.to_string();
			//element starts with tag
			if starts_with(&the_next, the_tag) && remove == true
			{
				//remove tag
				the_next = after_split(&the_next,"-");
				if all
				{
					remove = false;
				}
			}

			if new_content == ""
			{
				new_content.push_str(&the_next);
			}
			else
			{
				new_content.push_str(" ");
				new_content.push_str(&the_next);
			}
		}
		the_new_content = new_content;
	}
	//Parse Content as long as there is a Tag found at the beginning
	else if !is_in(&passed_content," ") && starts_with(&passed_content, the_tag)
	{
		//removing tag
		the_new_content = after_split(&passed_content,"-");
	}

	if the_new_content == ""
	{
		the_new_content = passed_content.clone();
	}
	return the_new_content;
}

fn banner()
{
	let cpl_version = get_cpl_version();
	let the_os = get_os();
//	let version = &the_version();
	println!("{}",cpl_version);
	println!("[Rust {}] on {}",SHELL_VERSION,the_os);
	println!("Type \"help\" for more information.");
}

fn gen_vect_and_array(name: &str, the_data_type: &str, new_vector_or_array: &str, action: &str, the_value: &str) -> String
{
/*
	println!("name: {}",name);
	println!("the_data_type: {}",the_data_type);
	println!("new_vector_or_array: {}",new_vector_or_array);
	println!("action: {}",action);
	println!("the_value: {}",the_value);
*/
	let mut new_name = String::from(name);
	let mut the_return = String::from("");
	let mut new_data_type = String::from(the_data_type);

	//https://www.w3schools.com/rust/rust_vectors.php
	if new_vector_or_array == "vector"
	{
		if action == "variable"
		{
			if the_value != ""
			{
				if starts_with(the_value,"[") && is_in(the_value,"]")
				{
					the_return.push_str("let mut ");
					the_return.push_str(&new_name);
//					the_return.push_str(" = vec![");
					the_return.push_str(" = ");
					the_return.push_str(&remove_tail(&gen_code("",&translate_tag(the_value)),".to_string()"));
//					the_return.push_str("]");
				}
				else
				{
					the_return.push_str("let mut ");
					the_return.push_str(&new_name);
					the_return.push_str(" = vec![");
					the_return.push_str(the_value);
					the_return.push_str("]");
				}
			}
			else
			{
				the_return.push_str("let mut ");
				the_return.push_str(&new_name);
				the_return.push_str(" = vec![");
				if the_data_type == "String"
				{
					the_return.push_str("\"\"");
				}
				the_return.push_str("]");
			}
		}
		else
		{
			if !is_in(&new_name,"[") && !is_in(&new_name,"]")
			{
				the_return.push_str(&new_name);
				the_return.push_str(".push(");
				the_return.push_str(&remove_tail(&gen_code("",&translate_tag(the_value)),".to_string()"));
//				the_return.push_str(&remove_tail(the_value,".to_string()"));
				the_return.push_str(")");
			}
			else
			{
				if the_value != ""
				{
					the_return.push_str(&new_name);
					the_return.push_str(" = ");
					the_return.push_str(&remove_tail(&gen_code("",&translate_tag(the_value)),".to_string()"));
//					the_return.push_str(&remove_tail(the_value,".to_string()"));
//					the_return.push_str(&the_value);
				}
				else
				{
					the_return.push_str(&new_name);
				}
			}
		}
	}
	//https://www.w3schools.com/rust/rust_arrays.php
	else if new_vector_or_array == "array"
	{
		let mut plc = String::from("");

		if action == "variable"
		{
			if is_in(&new_data_type,"[") && ends_with(&new_data_type,"]")
			{
				plc = after_split(&new_data_type,"[");
				plc = before_split(&plc,"]");
				new_data_type = before_split(&new_data_type,"[");
			}
			new_data_type = data_type(&new_data_type,false);
			if the_value != ""
			{
				if starts_with(the_value,"[") && is_in(the_value,"]")
				{
					the_return.push_str("let mut ");
					the_return.push_str(&new_name);
//					the_return.push_str(" = vec![");
					the_return.push_str(" = ");
					the_return.push_str(&gen_code("",&translate_tag(the_value)));
//					the_return.push_str("]");
				}
				else
				{
					the_return.push_str(&new_data_type);
					the_return.push_str(" ");
					the_return.push_str(&new_name);
					the_return.push_str("[");
					the_return.push_str(&plc);
					the_return.push_str("] = ");
					the_return.push_str(&gen_code("",&translate_tag(the_value)));
//					the_return.push_str(the_value);
				}
			}
			else
			{
				the_return.push_str(&new_data_type);
				the_return.push_str(" ");
				the_return.push_str(&new_name);
				the_return.push_str("[");
				the_return.push_str(&plc);
				the_return.push_str("]");
			}
		}
		else
		{
			if is_in(&new_name,"[") && ends_with(&new_name,"]")
			{
				plc = after_split(&new_name,"[");
				plc = before_split(&plc,"]");
				new_name = String::from(&before_split(&new_name,"["));
			}

			if the_value != ""
			{
				the_return.push_str(&new_name);
				the_return.push_str("[");
				the_return.push_str(&plc);
				the_return.push_str("] = ");
				the_return.push_str(&gen_code("",&translate_tag(the_value)));
//				the_return.push_str(the_value);
			}
			else
			{
				the_return.push_str(&new_name);
				the_return.push_str("[");
				the_return.push_str(&plc);
				the_return.push_str("]");
			}
		}
	}

	return the_return.to_string();
}

fn algo_tags(algo: &str) -> String
{
	let mut new_tags = String::from("");
	let mut action = String::new();
	let mut args = "".to_string();

	if is_in(&algo,":")
	{
		action = before_split(algo,":");
		args = after_split(algo,":");
	}

	if starts_with(&algo,"concat(") && is_in(&algo,"):") && args != ""
	{
		let mut return_key = String::from(&after_split(&action,"("));
		return_key = before_split(&return_key.to_string(),")");

		if is_in(&args,",")
		{
			let mut return_value = String::from("()");
			return_value.push_str(&return_key.to_string());
			let all_args: Vec<&str> = algo.split(",").collect();

			return_value = String::from(&join(&all_args,""));
			new_tags.push_str("()");
			new_tags.push_str(&return_key.to_string());
			new_tags.push_str(":");
			new_tags.push_str(&return_value.to_string());
		}
	}
	else if starts_with(&algo,"decre(") && is_in(&algo,"):") && args == ""
	{
		let mut return_key = after_split(&action,"(");
		return_key = before_split(&return_key,")");

		let mut return_value = String::from(&before_split(&return_key,")"));
		return_value.push_str(" ()- ()= ()1");
		new_tags.push_str("()");
		new_tags.push_str(&return_key.to_string());
		new_tags.push_str(&return_value.to_string());
	}
	else if starts_with(&algo,"decre(") && is_in(&algo,"):") && args != ""
	{
		let mut return_key = after_split(&action,"(");
		return_key = before_split(&return_key,")");

		let mut return_value = String::from(&before_split(&return_key,")"));
		return_value.push_str(" ()- ()= ()");
		return_value.push_str(&args);
		new_tags.push_str("()");
		new_tags.push_str(&return_key.to_string());
		new_tags.push_str(&return_value.to_string());
	}
	else if starts_with(&algo,"incre(") && is_in(&algo,"):") && args == ""
	{
		let mut return_key = after_split(&action,"(");
		return_key = before_split(&return_key,")");

		let mut return_value = String::from(&before_split(&return_key,")"));
		return_value.push_str(" ()+ ()= ()1");
		new_tags.push_str("()");
		new_tags.push_str(&return_key.to_string());
		new_tags.push_str(&return_value.to_string());
	}
	else if starts_with(&algo,"incre(") && is_in(&algo,"):") && args != ""
	{
		let mut return_value = String::new();
		let mut return_key = after_split(&action,"(");
		return_key = before_split(&return_key.to_string(),")");
		return_value.push_str(" ()+ ()= ()");
		return_value.push_str(&args);
		new_tags.push_str("()");
		new_tags.push_str(&return_key);
		new_tags.push_str(&return_value.to_string());
	}
	else if starts_with(&algo,"equals(") && is_in(&algo,"):") && args != ""
	{
		let mut is_call_method: bool = false;

		if starts_with(&args,"[")
		{
			is_call_method = true;
		}

		if starts_with(&action,"equals((")
		{
			let return_value: String = args;
			let mut return_key = after_split(&action,"(");
			return_key = after_split(&return_key,"(");

			let data_type = before_split(&return_key,")");

			return_key = after_split(&return_key,")");
			return_key = before_split(&return_key,")");
			if is_call_method == true
			{
				new_tags.push_str("(");
				new_tags.push_str(&data_type);
				new_tags.push_str(")");
				new_tags.push_str(&return_key);
				new_tags.push_str(":");
				new_tags.push_str(&return_value);
			}
			else
			{
				new_tags.push_str("(");
				new_tags.push_str(&data_type);
				new_tags.push_str(")");
				new_tags.push_str(&return_key);
				new_tags.push_str(":");
				new_tags.push_str(&return_value);
			}
		}
		else
		{
			let mut return_key = after_split(&action,"(");
			return_key = before_split(&return_key,")");
			if is_call_method == true
			{
				new_tags.push_str("()");
				new_tags.push_str(&return_key);
				new_tags.push_str(":");
				new_tags.push_str(&args);
			}
			else
			{
				new_tags.push_str("()");
				new_tags.push_str(&return_key);
				new_tags.push_str(":");
				new_tags.push_str(&args);
			}
		}
	}
	else if algo == "concat():" || algo == "decre():" || algo == "incre():" || algo == "equals():"
	{
		new_tags.push_str("");
	}
	else if algo == "main(cli):"
	{
		new_tags.push_str("[cli]main:");
	}
	else if algo == "main():"
	{
		new_tags.push_str("[]main:");
	}
	else
	{
		new_tags.push_str(algo);
	}

	return new_tags.to_string();
}

fn char_translate_from(message: &str) -> String
{
	let mut new_message: String = message.to_string();
	if is_in(&new_message,"==")
	{
		new_message = replace_all(&new_message, "==", "(-eq)")
	}

	if is_in(&new_message,"!=")
	{
		new_message = replace_all(&new_message, "!=", "(-ne)")
	}

	if is_in(&new_message,"<=")
	{
		new_message = replace_all(&new_message, "<=", "(-le)")
	}

	if is_in(&new_message,"<")
	{
		new_message = replace_all(&new_message, "<", "(-lt)")
	}

	if is_in(&new_message,">=")
	{
		new_message = replace_all(&new_message, ">=", "(-ge)")
	}

	if is_in(&new_message,">")
	{
		new_message = replace_all(&new_message, ">", "(-gt)")
	}

	if is_in(&new_message,"||")
	{
		new_message = replace_all(&new_message, "||", "(-or)")
	}

	if is_in(&new_message,"&&")
	{
		new_message = replace_all(&new_message, "&&", "(-and)")
	}

	if is_in(&new_message," ")
	{
		new_message = replace_all(&new_message, " ", "(-spc)")
	}

	return new_message;
}

fn char_translate_to(message: &str) -> String
{
	let mut new_message: String = message.to_string();
	if is_in(&new_message,"(-eq)")
	{
		new_message = replace_all(&new_message, "(-eq)"," == ")
	}

	if is_in(&new_message,"(-ne)")
	{
		new_message = replace_all(&new_message, "(-ne)"," != ")
	}

	if is_in(&new_message,"(-le)")
	{
		new_message = replace_all(&new_message, "(-le)"," <= ")
	}

	if is_in(&new_message,"(-lt)")
	{
		new_message = replace_all(&new_message, "(-lt)"," < ")
	}

	if is_in(&new_message,"(-ge)")
	{
		new_message = replace_all(&new_message, "(-ge)"," >= ")
	}

	if is_in(&new_message,"(-gt)")
	{
		new_message = replace_all(&new_message, "(-gt)"," > ")
	}

	if is_in(&new_message,"(-spc)")
	{
		new_message = replace_all(&new_message, "(-spc)"," ")
	}

	return new_message;
}	

fn translate_tag(input: &str) -> String
{
//	let debug_1 = DEBUG_1;
//	let debug_2 = DEBUG_2;

	let tag_name: String = "translate".to_string();

	unsafe
	{
		//layer 1 debugging
		if DEBUG_1
		{
			println!("{}[Input]:> {}",tag_name,input);
		}
	}

	let mut the_return = String::new();
	let mut action = String::from(input);
	let mut value: String = "".to_string();
//	let new_tag: String = "".to_string();
	let mut the_nest = String::new();
	let mut parent: String = "".to_string();
	let mut content_for: String = "".to_string();
//	let mut the_data_type: String = "".to_string();
//	String OldDataType = "";

	//content for parent loops/logic
	if starts_with(&action, "<-")
	{
		action = after_split(&action,"-");
		parent = "parent-".to_string();
	}
	//content for future parent loops/logic
	else if starts_with(&action, "<<")
	{
		action = after_split(&action,"<");
		parent = "parent-".to_string();
	}
	//content for logic
	else if starts_with(&action, "+-")
	{
		action = after_split(&action,"-");
		content_for = "logic-".to_string();
	}
	//content for loops
	else if starts_with(&action, "o-")
	{
		action = after_split(&action,"-");
		content_for = "loop-".to_string();
	}
	//content for methods
	else if starts_with(&action, "[]-")
	{
		action = after_split(&action,"-");
		content_for = "method-".to_string();
	}
	//content for classes
	else if starts_with(&action, "{c}-")
	{
		action = after_split(&action,"-");
		content_for = "class-".to_string();
	}
	//constructor for classes
	else if starts_with(&action, "{const}-")
	{
		action = after_split(&action,"-");
//		content_for = "point:".to_string();
	}
	//content for classes
	else if starts_with(&action, "{s}-")
	{
		action = after_split(&action,"-");
		content_for = "struct-".to_string();
	}

	// ">" becomes "nest-"
	while starts_with(&action, ">")
	{
		action = after_split(&action,">");
		the_nest.push_str("nest-");
	}

	unsafe
	{
		//layer 2 debugging
		if DEBUG_2
		{
			println!("{}[Parent]:>> {}",tag_name,parent);
			println!("{}[ContentFor]:>> {}",tag_name,content_for);
			println!("{}[Nest]:>> {}",tag_name,the_nest);
			println!("{}[Action]:>> {}",tag_name,action);
		}
	}

	if starts_with(&action,"concat(") || starts_with(&action,"incre(") || starts_with(&action,"decre(") || starts_with(&action,"equals(") || starts_with(&action,"main(")
	{
		let algo = algo_tags(&action);
		if is_in(&algo," ")
		{
			let algo_tages: Vec<&str> = algo.split(" ").collect();
			for new_algo_tag in &algo_tages
			{
				if the_return.to_string() == ""
				{
					the_return.push_str(&parent);
					the_return.push_str(&content_for);
					the_return.push_str(&the_nest.to_string());
					the_return.push_str(&translate_tag(new_algo_tag));
				}
				else
				{
					the_return.push_str(" ");
					the_return.push_str(&parent);
					the_return.push_str(&content_for);
					the_return.push_str(&the_nest.to_string());
					the_return.push_str(&translate_tag(new_algo_tag));
				}

				if starts_with(&action,"equals(")
				{
					the_return.push_str(" ");
					the_return.push_str(&parent);
					the_return.push_str(&content_for);
					the_return.push_str(&the_nest.to_string());
					the_return.push_str(&translate_tag("el"));
				}
			}
		}
		else
		{
			the_return.push_str(&parent);
			the_return.push_str(&content_for);
			the_return.push_str(&the_nest.to_string());
			the_return.push_str(&translate_tag(&algo));
			if starts_with(&action,"equals(")
			{
				the_return.push_str(" ");
				the_return.push_str(&parent);
				the_return.push_str(&content_for);
				the_return.push_str(&the_nest.to_string());
				the_return.push_str(&translate_tag("el"));
			}
		}

	}
	//convert if, and else-if, to the old tags
	else if starts_with(&action, "if:") || starts_with(&action, "else-if:") || starts_with(&action, "switch:")
	{
		value = after_split(&action,":");
		action = before_split(&action,":");
		let new_tag = ["logic:",&action].concat();

		//translate normal conditional chars to be translated later
		value = char_translate_from(&value).to_string();

		value = ["logic-condition:",&value].concat();
		the_return.push_str(&parent);
		the_return.push_str(&content_for);
		the_return.push_str(&the_nest.to_string());
		the_return.push_str(&new_tag);
		the_return.push_str(" ");
		the_return.push_str(&value);
	}
	else if starts_with(&action, "case:") || starts_with(&action, "default:")
	{
		value = after_split(&action,":");
		action = before_split(&action,":");
		let new_tag = ["logic:",&action].concat();

		//translate normal conditional chars to be translated later
		value = char_translate_from(&value).to_string();

		value = ["logic-condition:",&value].concat();
		the_nest.push_str("nest-");
		the_return.push_str(&parent);
		the_return.push_str(&content_for);
		the_return.push_str(&the_nest.to_string());
		the_return.push_str(&new_tag);
		the_return.push_str(" ");
		the_return.push_str(&value);
	}
	else if starts_with(&action, "default:")
	{
		value = after_split(&action,":");
		action = before_split(&action,":");
		let new_tag = ["logic:",&action].concat();

		//translate normal conditional chars to be translated later
		value = char_translate_from(&value).to_string();

		value = ["logic-condition:",&value].concat();
		the_nest.push_str("nest-");
		the_return.push_str(&parent);
		the_return.push_str(&content_for);
		the_return.push_str(&the_nest.to_string());
		the_return.push_str(&new_tag);
		the_return.push_str(" ");
		the_return.push_str(&value);
	}
	//convert else to the old tags
	else if &action == "else"
	{
		let new_tag = ["logic:",&action].concat();
		the_return.push_str(&parent);
		the_return.push_str(&content_for);
		the_return.push_str(&the_nest.to_string());
		the_return.push_str(&new_tag);
	}
	//convert while, for, and do-while to the old tags
	else if starts_with(&action, "while:") || starts_with(&action, "for:") || starts_with(&action, "do-while:")
	{
		value = after_split(&action,":");
		action = before_split(&action,":");
		let new_tag = ["loop:",&action].concat();

		//translate normal conditional chars to be translated later
		value = char_translate_from(&value).to_string();

		value = ["loop-condition:",&value].concat();
		the_return.push_str(&parent);
		the_return.push_str(&content_for);
		the_return.push_str(&the_nest.to_string());
		the_return.push_str(&new_tag);
		the_return.push_str(" ");
		the_return.push_str(&value);
	}
	//class or struct
	else if starts_with(&action, "{") && is_in(&action,"}")
	{
		let mut the_data_type = before_split(&action,"}");
		the_data_type = after_split(&the_data_type,"{");
		action = after_split(&action,"}");

		if is_in(&the_data_type,"-")
		{
			let parent_class = after_split(&the_data_type,"-");
			the_data_type = before_split(&the_data_type,"-");
			if the_data_type != "template"
			{
				action = [&action,"-",&parent_class].concat();
			}
		}

		if is_in(&action,":")
		{
			value = after_split(&action,":");
			action = before_split(&action,":");
		}

		if &value != ""
		{
			the_return.push_str(&the_data_type);
			the_return.push_str(":");
			the_return.push_str(&action);
			the_return.push_str(" params:");
			the_return.push_str(&value);
		}
		else
		{
			the_return.push_str(&the_data_type);
			the_return.push_str(":");
			the_return.push_str(&action);
		}
	}
	//method
	else if starts_with(&action, "[") && is_in(&action,"]")
	{
		let mut the_data_type = before_split(&action,"]");
		the_data_type = after_split(&the_data_type,"[");
		action = after_split(&action,"]");
		//calling a function
		if starts_with(&action, ":")
		{
			value = after_split(&action,":");
			action = the_data_type;
			if &value != ""
			{
				the_return.push_str(&parent);
				the_return.push_str(&content_for);
				the_return.push_str("stmt:method-");
				the_return.push_str(&action);
				the_return.push_str(" params:");
				the_return.push_str(&value);
			}
			else
			{
				the_return.push_str(&parent);
				the_return.push_str(&content_for);
				the_return.push_str("stmt:method-");
				the_return.push_str(&action);
			}
		}
		//is a function
		else
		{
			the_data_type = data_type(&the_data_type,false);
			if is_in(&action,":")
			{
				value = after_split(&action,":");
				action = before_split(&action,":");
			}

			if &value != ""
			{
				the_return.push_str(&parent);
				the_return.push_str(&content_for);
				the_return.push_str(&the_nest.to_string());
				the_return.push_str("method:(");
				the_return.push_str(&the_data_type);
				the_return.push_str(")");
				the_return.push_str(&action);
				the_return.push_str(" params:");
				the_return.push_str(&value);
			}
			else
			{
				the_return.push_str(&parent);
				the_return.push_str(&content_for);
				the_return.push_str(&the_nest.to_string());
				the_return.push_str("method:(");
				the_return.push_str(&the_data_type);
				the_return.push_str(")");
				the_return.push_str(&action);
			}
		}
	}
	//variables
	else if starts_with(&action, "(") && is_in(&action,")")
	{
		let mut the_data_type = before_split(&action,")");
		the_data_type = after_split(&the_data_type,"(");
		action = after_split(&action,")");

		if starts_with(&the_data_type,"a:")
		{
			the_data_type = after_split(&the_data_type,":");
			the_data_type = [&the_data_type,":array"].concat();
		}

		if starts_with(&the_data_type,"v:")
		{
			the_data_type = after_split(&the_data_type,":");
			the_data_type = [&the_data_type,":vector"].concat();
		}

		//replacing data type to represent the variable
		if starts_with(&action,":")
		{
			action = ["",&the_data_type,&action].concat();
			if !is_in(&the_data_type,"array") && !is_in(&the_data_type,"vector")
			{
				the_data_type = "".to_string();
			}
		}

		if is_in(&action,":")
		{
			value = after_split(&action,":");
			action = before_split(&action,":");
		}

		if action.to_string() != "" && value.to_string() != ""
		{
			if starts_with(&value,"vector:") || starts_with(&value,"array:")
			{
				value = after_split(&value,":");
			}

			if !starts_with(&value,"stmt:") && !starts_with(&value,"[")
			{
				value = ["stmt:",&value].concat();
			}

			if content_for == "logic-"
			{
				value = ["+-",&the_nest.to_string(),&value].concat();
			}
			else if content_for == "loop-"
			{
				value = ["o-",&the_nest.to_string(),&value].concat();
			}
			else if content_for == "method-"
			{
				value = ["[]-",&the_nest.to_string(),&value].concat();
			}
			else if content_for == "class-"
			{
				value = ["{}-",&the_nest.to_string(),&value].concat();
			}

			if starts_with(&value,"[") && !is_in(&value,"]")
			{
				//translate value, if needed
				value = translate_tag(&value);
			}

			if starts_with(&value,"\"")
			{
				value = ["stmt:",&value].concat();
			}

			if starts_with(&value,"vector:") || starts_with(&value,"array:")
			{
				the_return.push_str(&parent);
				the_return.push_str(&content_for);
				the_return.push_str("var:(");
				the_return.push_str(&the_data_type);
				the_return.push_str(")");
				the_return.push_str(&action);
				the_return.push_str("= ");
				the_return.push_str(&value);
			}
			else if ends_with(&the_data_type,":vector") || ends_with(&the_data_type,":array")
			{
				if !starts_with(&value,"[") && !is_in(&value,"]")
				{
					value = after_split(&value,":");
				}
				the_return.push_str(&parent);
				the_return.push_str(&content_for);
				if the_data_type == [&action,":vector"].concat() || the_data_type == [&action,":array"].concat()
				{
					the_return.push_str("stmt:<");
				}
				else
				{
					the_return.push_str("var:<");
				}
				the_return.push_str(&the_data_type);
				the_return.push_str(">");
				the_return.push_str(&action);
				the_return.push_str(":");
				the_return.push_str(&value);
			}
			else
			{
				the_return.push_str(&parent);
				the_return.push_str(&content_for);
				the_return.push_str(&the_nest.to_string());
				the_return.push_str("var:(");
				the_return.push_str(&the_data_type);
				the_return.push_str(")");
				the_return.push_str(&action);
				the_return.push_str("= ");
				the_return.push_str(&value);
			}
		}
		else if action.to_string() == ""
		{
			if ends_with(&the_data_type,":vector")
			{
				action = the_data_type.to_string();
				action = before_split(&action,":");
				the_return.push_str(&parent);
				the_return.push_str(&content_for);
				the_return.push_str(&the_nest.to_string());
				the_return.push_str("stmt:<");
				the_return.push_str(&the_data_type);
				the_return.push_str(">");
				the_return.push_str(&action);
			}
		}
		else
		{
			the_return.push_str(&parent);
			the_return.push_str(&content_for);
			if ends_with(&the_data_type,":vector")
			{
				the_return.push_str("var:<");
				the_return.push_str(&the_data_type);
//				the_return.push_str(">:");
				the_return.push_str(">");
			}
			else
			{
				the_return.push_str("var:(");
				the_return.push_str(&the_data_type);
				the_return.push_str(")");
			}
			the_return.push_str(&action);
		}
	}

	//This is an example of handling vecotors and arrays
	//	<type>name:value
	//
	//if value is marked a method, this a vector
	//	<int>list:[getInt]:()numbers
	//if value is marked a static, this is an array
	//	<int>list:()one,()two
	//
	//to assign a value
	//	<list[0]>:4
	//to get from value, seeing there is an index
	//	<list[0]>:
	//to append vectors
	//	<list>:4

	//vectors or arrays
	else if starts_with(&action, "<") && is_in(&action,">") && !starts_with(&action, "<<") && !starts_with(&action, "<-")
	{
		let mut vector_or_array: String = "".to_string();
		let mut the_data_type = before_split(&action,">");
		the_data_type = after_split(&the_data_type,"<");
		action = after_split(&action,">");

		//replacing data type to represent the variable
		if starts_with(&action,":")
		{
			action = ["",&the_data_type,&action].concat();
			the_data_type = "".to_string();
		}

		if is_in(&action,":")
		{
			value = after_split(&action,":");
			action = before_split(&action,":");

			if ends_with(&action,"]") && &value != ""
			{
				vector_or_array = "array:".to_string();
			}

			if vector_or_array == ""
			{
				if starts_with(&value,"[")
				{
					vector_or_array = "vector:".to_string();
				}
				else
				{
					vector_or_array = "array:".to_string();
				}
			}
		}

		if the_data_type != ""
		{
			if ends_with(&the_data_type,"]")
			{
				vector_or_array = "array:".to_string();
			}
			else
			{
				vector_or_array = "vector:".to_string();
			}

			if &value != ""
			{
				the_return.push_str(&parent);
				the_return.push_str(&content_for);
				the_return.push_str("var:<");
				the_return.push_str(&vector_or_array);
				the_return.push_str(&the_data_type);
				the_return.push_str(">");
				the_return.push_str(&action);
				the_return.push_str(":");
				the_return.push_str(&value);
			}
			else
			{
				the_return.push_str(&parent);
				the_return.push_str(&content_for);
				the_return.push_str("var:<");
				the_return.push_str(&vector_or_array);
				the_return.push_str(&the_data_type);
				the_return.push_str(">");
				the_return.push_str(&action);
			}
		}
		else
		{
			if value != ""
			{
				the_return.push_str(&parent);
				the_return.push_str(&content_for);
				the_return.push_str("stmt:<");
				the_return.push_str(&vector_or_array);
				the_return.push_str(&the_data_type);
				the_return.push_str(">");
				the_return.push_str(&action);
				the_return.push_str(":");
				the_return.push_str(&value);
			}
			else
			{
				the_return.push_str(&parent);
				the_return.push_str(&content_for);
				the_return.push_str("stmt:<");
				the_return.push_str(&vector_or_array);
				the_return.push_str(&the_data_type);
				the_return.push_str(">");
				the_return.push_str(&action);
			}
		}
	}
	else if action == "el"
	{
		the_return.push_str(&parent);
		the_return.push_str(&content_for);
		the_return.push_str("stmt:endline");
	}
	else if action == "nl"
	{
		the_return.push_str(&parent);
		the_return.push_str(&content_for);
		the_return.push_str("stmt:newline");
	}
	else if action == "tab"
	{
		the_return.push_str(&parent);
		the_return.push_str(&content_for);
		the_return.push_str("stmt:");
		the_return.push_str(&action);
	}
	else
	{
		if &value != ""
		{
			the_return.push_str(&parent);
			the_return.push_str(&content_for);
			the_return.push_str(&the_nest.to_string());
			the_return.push_str(&action);
			the_return.push_str(":");
			the_return.push_str(&value);
		}
		else
		{
			the_return.push_str(&parent);
			the_return.push_str(&content_for);
			the_return.push_str(&the_nest.to_string());
			the_return.push_str(&action);
		}
	}

	unsafe
	{
		//layer 2 debugging
		if DEBUG_2
		{
			println!("{}[return]:>>>",tag_name);
			println!("{}\t{{",tag_name);
			println!("{}",the_return.to_string());
			println!("{}\t}}",tag_name);
		}
	}

	return the_return.to_string();
}

fn handle_names(the_name: &str) -> String
{
//	let s = "Hello world!";
	let char_vec: Vec<char> = the_name.chars().collect();
	let mut the_return = String::new();
	let mut found = false;
	for c in char_vec
	{
		if c.is_alphabetic() == false
		{
			found = false;
		}

		if c.is_uppercase() && found == false
		{
			the_return.push_str(&c.to_lowercase().to_string());
			found = true;
		}
		else if c.is_uppercase() && found == true
		{
			the_return.push_str("_");
			the_return.push_str(&c.to_lowercase().to_string());
		}
		else
		{
			the_return.push_str(&c.to_string());
		}
	}
	return the_return.to_string();
}

fn handle_tabs(_called_by: &str, tabs: &str, content: &str) -> String
{
	let mut new_tabs = String::from("");
	if content != "stmt:endline" && content != "stmt:newline"
	{
		if starts_with(content,"stmt:") || starts_with(content,"var:")
		{
			let all_tabs: Vec<&str> = tabs.split("\t").collect();
			let mut lp = 0;
			let end = len_a(&all_tabs);
			while lp != (end - 1)
			{
				new_tabs.push_str("stmt:tab ");
				lp += 1;
			}
		}
	}
	return new_tabs.to_string();
}

fn borrow_value(the_data_type: &str, called_by: &str) -> String
{
	let share: String;
	if called_by == "method-params"
	{
		let value: String = data_type(the_data_type, false);
		if value == "String"
		{
			share = "&str".to_string();
		}
		else
		{
			share = the_data_type.to_owned();
		}
	}
	else
	{
		share = the_data_type.to_owned();
	}

	return share;
}

fn data_type(the_type: &str, get_null: bool) -> String
{
	if get_null == false
	{
		//handle strings
		if the_type == "String" || the_type == "string" || the_type == "std::string"
		{
			return "String".to_string();
		}
		else if the_type == "auto" || the_type == "Object" || the_type == "object"
		{
			return "auto".to_string();
		}
		else if the_type == "boolean" || the_type == "bool"
		{
			return "bool".to_string();
		}
		else if the_type == "i32" || the_type == "int"
		{
			return "i32".to_string();
		}
		else
		{
			return the_type.to_string();
		}
	}
	else if get_null == true
	{
		if the_type == "String" || the_type == "string" || the_type == "std::string"
		{
			return "\"\".to_string()".to_string();
		}
		else if the_type == "boolean" || the_type == "bool"
		{
			return "false".to_string();
		}
		else if the_type == "i32" || the_type == "int"
		{
			return "0".to_string();
		}
		else
		{
			return the_type.to_string();
		}
	}
	else if the_type == "false" || the_type == "False"
	{
		return "false".to_string();
	}
	else if the_type == "true" || the_type == "True"
	{
		return "true".to_string();
	}
	else
	{
/*
		if get_null == false
		{
			return the_type.to_string();
		}
		else
		{
			return "".to_string();
		}
*/
		return the_type.to_string();
	}
}

fn gen_conditions(input: &str) -> String
{
//	let debug_1 = DEBUG_1;
//	let debug_2 = DEBUG_2;

	let tag_name: String = "conditions".to_string();

	unsafe
	{
		//layer 1 debugging
		if DEBUG_1
		{
			println!("{}[input]:> {}",tag_name,input);
		}
	}

	let mut condit = handle_names(&after_split(&input,":"));

	if is_in(&condit,"(-eq)")
	{
		condit = replace_all(&condit, "(-eq)"," == ");
	}

	if is_in(&condit,"(-le)")
	{
		condit = replace_all(&condit, "(-le)"," <= ");
	}

	if is_in(&condit,"(-lt)")
	{
		condit = replace_all(&condit, "(-lt)"," < ");
	}

	if is_in(&condit,"(-ge)")
	{
		condit = replace_all(&condit, "(-ge)"," >= ");
	}

	if is_in(&condit,"(-gt)")
	{
		condit = replace_all(&condit, "(-gt)"," > ");
	}

	if is_in(&condit,"(-ne)")
	{
		condit = replace_all(&condit, "(-ne)"," != ");
	}

	if is_in(&condit,"(-spc)")
	{
		condit = replace_all(&condit, "(-spc)"," ");
	}

	if is_in(&condit," ")
	{
		let mut tmp = String::from("");
		let conditions: Vec<&str> = condit.split(" ").collect();
		let mut lp = 0;
		let end = len_a(&conditions);
		while lp != end
		{
			let keep = String::from(&translate_tag(&conditions[lp]));
			let tmp_keep = String::from(&gen_code("",&keep.to_string()));
			if tmp_keep == ""
			{
				if tmp.to_string() == ""
				{
					tmp.push_str(&keep);
				}
				else
				{
					tmp.push_str(" ");
					tmp.push_str(&keep);
				}
			}
			else
			{
				if tmp.to_string() == ""
				{
					tmp.push_str(&tmp_keep);
				}
				else
				{
					tmp.push_str(" ");
					tmp.push_str(&tmp_keep);
				}
			}
			lp += 1;
		}
//		condit = join(&conditions, " ");
		condit = tmp.to_string();
	}
	else
	{
		let mut tmp = data_type(&condit,false);
		let old_condit = &tmp.clone();
		condit = translate_tag(&tmp);
		tmp = gen_code("",&condit);

		if tmp == ""
		{
			tmp = old_condit.to_string();
		}
		condit = tmp;
	}
	//logic
	if is_in(&condit,"(-not)")
	{
		condit = replace_all(&condit, "(-not)","!");
	}

	if is_in(&condit,"(-or)")
	{
		condit = replace_all(&condit, "(-or)"," || ");
	}

	if is_in(&condit,"(-and)")
	{
		condit = replace_all(&condit, "(-and)"," && ");
	}
/*
	if starts_with(condit, "(")
	{
		condit = condit[1:len(Condit)]
	}
	if ends_with(&condit, ")")
	{
		condit = rem_last_char(&condit, 1).to_string();
	}
*/
	return condit;
}

//params:
fn gen_parameters(input: &str, called_by: &str) -> String
{
//	let debug_1 = DEBUG_1;
//	let debug_2 = DEBUG_2;

	let tag_name: String = "params".to_string();
	let mut name: String;
	let mut the_params = after_split(input,":");
	let mut new_params = String::new();

	unsafe
	{
		//layer 1 debugging
		if DEBUG_1
		{
			println!("{}[Tag]:> {}",tag_name,new_params);
			println!("{}[Called by]:> {}",tag_name,called_by);
		}
	}

	if called_by == "class" || called_by == "method" || called_by == "stmt"
	{

		//params:&self
		if starts_with(&the_params,"&self,")
		{
			the_params = after_split(&the_params,",");
			new_params.push_str("&self, ");
		}
		
		//param-type,param-type,param-type
		if starts_with(&the_params,"(") && is_in(&the_params,")") && is_in(&the_params,",")
		{
			//param
//			name = handle_names(&before_split(&the_params,","));
			name = before_split(&the_params,",");
			let mut more = after_split(&the_params,",");
			let mut the_type = before_split(&name,")");

			name = after_split(&name,")");
			the_type = after_split(&the_type,"(");
			the_type = data_type(&the_type, false);

			let mut more_params = String::new();
			more_params.push_str("params:");
			more_params.push_str(&more);
			more = gen_parameters(&more_params.to_string(), &called_by);

			//param: type, param: type, param: type
			new_params.push_str(&handle_names(&name));
			new_params.push_str(": ");
//			new_params.push_str(&the_type);
			new_params.push_str(&borrow_value(&the_type, &[called_by,"-params"].concat()));
			new_params.push_str(", ");
			new_params.push_str(&more);
		}
		//param-type
		else if starts_with(&the_params,"(") && is_in(&the_params,")")
		{
//			name = handle_names(&after_split(&the_params,")"));
			name = after_split(&the_params,")");
			let mut the_type = before_split(&the_params,")");
			the_type = after_split(&the_type,"(");
			the_type = data_type(&the_type, false);

			//param: type
			new_params.push_str(&handle_names(&name));
			new_params.push_str(": ");
//			new_params.push_str(&the_type);
			new_params.push_str(&borrow_value(&the_type, &[called_by,"-params"].concat()));
		}
		else
		{
			new_params.push_str(&handle_names(&the_params));
		}
	}

	unsafe
	{
		//layer 2 debugging
		if DEBUG_2
		{
			println!("{}[return]:>>>",tag_name);
			println!("{}\t{{",tag_name);
			println!("{}",new_params.to_string());
			println!("{}\t}}",tag_name);
		}
	}

	return new_params.to_string();
}

fn gen_struct(the_name: &str, the_content: &str) -> String
{
//	let debug_1 = DEBUG_1;
//	let debug_2 = DEBUG_2;

	let tag_name: String = "struct".to_string();
	let new_name = after_split(the_name,":");
	let mut passed_content = the_content.to_string();
	let mut the_complete = String::new();
	let mut struct_var = String::from("");
	let mut the_process: String;

	unsafe
	{
		//layer 1 debugging
		if DEBUG_1
		{
			println!("{}[Tag]:> {}",tag_name,new_name);
			println!("{}[Content]:> {}",tag_name,passed_content);
		}
	}


	while starts_with(&passed_content, "struct-var") || starts_with(&passed_content, "struct-stmt") || starts_with(&passed_content, "var") || starts_with(&passed_content, "stmt")
	{
		passed_content = replace_tag(&passed_content, "struct-",true);

		if is_in(&passed_content," ")
		{
			the_process = before_split(&passed_content," ");
			passed_content = after_split(&passed_content," ");
		}
		else
		{
			the_process = passed_content;
			passed_content = "".to_string();
		}

		let auto_tabs = handle_tabs("struct","\t",&the_process);
		if auto_tabs != ""
		{
			struct_var.push_str(&gen_code("\t",&auto_tabs));
		}
		the_process = after_split(&gen_code("\t",&the_process)," ");

		if the_process != ""
		{
			struct_var.push_str(&the_process);
			struct_var.push_str(",\n");
		}
	}

	the_complete.push_str("struct ");
	the_complete.push_str(&handle_names(&new_name));
	the_complete.push_str(" {\n");
	if ends_with(&struct_var.to_string(),",\n")
	{
		struct_var.pop();
		struct_var.pop();
		struct_var.push_str("\n");
	}
	the_complete.push_str(&struct_var.to_string());
	the_complete.push_str("}\n");

	unsafe
	{
		//layer 2 debugging
		if DEBUG_2
		{
			println!("{}[return]:>>>",tag_name);
			println!("{}\t{{",tag_name);
			println!("{}",the_complete);
			println!("{}\t}}",tag_name);
		}
	}

	return the_complete;
}

fn gen_class(the_name: &str, the_content: &str) -> String
{
//	let debug_1 = DEBUG_1;
//	let debug_2 = DEBUG_2;

	let tag_name: String = "class".to_string();
	let mut passed_content = the_content.to_string();
	let mut new_name = the_name.to_string();
	let mut the_complete = String::new();
	let mut the_private_vars = String::from("");
	let mut the_public_vars = String::from("");
	let mut the_protected_vars = String::from("");
	let the_process: String;
	let mut the_params = String::from("");
	let mut class_content = String::new();
//	let mut constructor: String = "".to_string();
	let mut const_content = String::new();
//	let inheritance: String = "".to_string();
	let mut parent_class: String = "".to_string();
	new_name = after_split(&new_name,":");

	unsafe
	{
		//layer 1 debugging
		if DEBUG_1
		{
			println!("{}[Tag]:> {}",tag_name,new_name);
			println!("{}[Content]:> {}",tag_name,passed_content);
		}
	}

	if is_in(&new_name,"-")
	{
		parent_class = after_split(&new_name,"-");
		new_name = before_split(&new_name,"-");
	}

	let struct_name = ["struct:",&new_name].concat();

	//handle constructor content
	if starts_with(&passed_content,"method-")
	{
		while !starts_with(&passed_content,"class-") && &passed_content != ""
		{
			if is_in(&passed_content," ")
			{
				const_content.push_str(" ");
				const_content.push_str(&before_split(&passed_content," "));
				passed_content = after_split(&passed_content," ");
			}
			else
			{
				const_content.push_str(" ");
				const_content.push_str(&passed_content);
				passed_content = "".to_string();
			}
		}
	}

	if starts_with(&passed_content, "params:") && the_params == ""
	{
		if is_in(&passed_content," ")
		{
			the_process = before_split(&passed_content," ");
			passed_content = after_split(&passed_content," ");
		}
		else
		{
			the_process = passed_content;
			passed_content = "".to_string();
		}
//		the_params = Parameters(the_process,"class");
		the_params = the_process;
	}

	//handle constructor content
	if starts_with(&passed_content,"method-")
	{
		while !starts_with(&passed_content,"class-") && passed_content != ""
		{
			let item: String;

			if is_in(&passed_content," ")
			{
				item = before_split(&passed_content," ");
				passed_content = after_split(&passed_content," ");
			}
			else
			{
				item = passed_content;
				passed_content = "".to_string();
			}
			class_content.push_str(" ");
			class_content.push_str(&item);
		}
	}

	//class constructor
	if the_params != ""
	{
		class_content.push_str(&gen_code("\t",&["method:({})",&new_name," ",&the_params,&const_content.to_string()].concat()));
	}
	else
	{
		class_content.push_str(&gen_code("\t",&["method:({})",&new_name," params:&self ",&const_content.to_string()].concat()));
	}

	if is_in(&passed_content," class-")
	{
		let old_passed_content = passed_content;
		let cmds: Vec<&str> = old_passed_content.split(" class-").collect();
		for item in &cmds
		{
			passed_content = replace_tag(&item, "class-",false);

			if starts_with(&passed_content,&["method:()",&the_name," "].concat())
			{
				passed_content = after_split(&passed_content," ");
				passed_content = ["method:({{}})",&the_name," ",&passed_content].concat();
			}
			else if passed_content == ["method:()",&the_name].concat()
			{
				passed_content = ["method:({{}})",&the_name].concat();
			}

			if starts_with(&passed_content, "method:")
			{
				if is_in(&passed_content," ")
				{
					let mut fix_params: String = after_split(&passed_content," ");
					passed_content = before_split(&passed_content," ");
					if starts_with(&fix_params,"params:")
					{
						fix_params = ["params:&self,",&after_split(&fix_params,":")].concat();
					}
					else
					{
						fix_params = ["params:&self ",&fix_params].concat();
					}
					passed_content = [&passed_content," ",&fix_params].concat();
				}
				class_content.push_str(&gen_code("\t",&passed_content));
			}
			else if starts_with(&passed_content, "var")
			{
				if starts_with(&passed_content, "var(public)")
				{
					let mut var_content: String = after_split(&passed_content,":");
//					println!("{}",var_content);
					var_content = ["struct-var:",&var_content].concat();
//					println!("{}",var_content);
//					the_public_vars.push_str(&gen_code("\t",&var_content));
					if the_public_vars.to_string() == ""
					{
						the_public_vars.push_str(&var_content);
					}
					else
					{
						the_public_vars.push_str(" ");
						the_public_vars.push_str(&var_content);
					}
				}
				else if starts_with(&passed_content, "var(private)")
				{
					let mut var_content: String = after_split(&passed_content,":");
//					println!("{}",var_content);
					var_content = ["struct-var:",&var_content].concat();
//					println!("{}",var_content);
//					the_private_vars.push_str(&gen_code("\t",&var_content));
					if the_private_vars.to_string() == ""
					{
						the_private_vars.push_str(&var_content);
					}
					else
					{
						the_private_vars.push_str(" ");
						the_private_vars.push_str(&var_content);
					}
				}
				else if starts_with(&passed_content, "var(protected)")
				{
					let mut var_content: String = after_split(&passed_content,":");
//					println!("{}",var_content);
					var_content = ["struct-var:",&var_content].concat();
//					println!("{}",var_content);
//					the_protected_vars.push_str(&gen_code("\t",&var_content));
					if the_protected_vars.to_string() == ""
					{
						the_protected_vars.push_str(&var_content);
					}
					else
					{
						the_protected_vars.push_str(" ");
						the_protected_vars.push_str(&var_content);
					}
				}
				else
				{
					class_content.push_str(&gen_code("\t",&passed_content));
				}
			}
			else
			{
				class_content.push_str(&gen_code("\t",&passed_content));
			}
		}
	}
	else if is_in(&passed_content," method:")
	{
		let cmds: Vec<&str> = passed_content.split(" method:").collect();
		for item in &cmds
		{
			if starts_with(&item, "method:")
			{
				class_content.push_str(&gen_code("\t",&item));
			}
			else
			{
				class_content.push_str(&gen_code("\t",&["method:",item].concat()));
			}
		}
	}
	else
	{
		passed_content = replace_tag(&passed_content, "class-",false);
		if starts_with(&passed_content,&["method:()",&the_name].concat())
		{
			passed_content = after_split(&passed_content,")");
			passed_content = ["method:({})",&passed_content].concat();
		}
		class_content.push_str(&gen_code("\t",&passed_content));
	}

	if parent_class != ""
	{
		let mut new_vars = String::from("");
		new_vars.push_str("struct-var:(");
		new_vars.push_str(&parent_class);
		new_vars.push_str(")parent");

		if the_public_vars.to_string() != "" && the_private_vars.to_string() == "" && the_protected_vars.to_string() == ""
		{
			new_vars.push_str(" ");
			new_vars.push_str(&the_public_vars.to_string());
		}
		else if the_public_vars.to_string() != "" && the_private_vars.to_string() != "" && the_protected_vars.to_string() == ""
		{
			new_vars.push_str(" ");
			new_vars.push_str(&the_public_vars.to_string());
			new_vars.push_str(" ");
			new_vars.push_str(&the_private_vars.to_string());
		}
		else if the_public_vars.to_string() != "" && the_private_vars.to_string() == "" && the_protected_vars.to_string() != ""
		{
			new_vars.push_str(" ");
			new_vars.push_str(&the_public_vars.to_string());
			new_vars.push_str(" ");
			new_vars.push_str(&the_protected_vars.to_string());
		}
		else if the_public_vars.to_string() != "" && the_private_vars.to_string() != "" && the_protected_vars.to_string() != ""
		{
			new_vars.push_str(" ");
			new_vars.push_str(&the_public_vars.to_string());
			new_vars.push_str(" ");
			new_vars.push_str(&the_private_vars.to_string());
			new_vars.push_str(" ");
			new_vars.push_str(&the_protected_vars.to_string());
		}
		else if the_public_vars.to_string() == "" && the_private_vars.to_string() != "" && the_protected_vars.to_string() != ""
		{
			new_vars.push_str(" ");
			new_vars.push_str(&the_private_vars.to_string());
			new_vars.push_str(" ");
			new_vars.push_str(&the_protected_vars.to_string());
		}

		the_complete.push_str(&gen_struct(&struct_name, &new_vars.to_string()));
		the_complete.push_str("\n");
	}
	else
	{
		let mut new_vars = String::from("");

		if the_public_vars.to_string() != "" && the_private_vars.to_string() == "" && the_protected_vars.to_string() == ""
		{
			new_vars.push_str(&the_public_vars.to_string());
		}
		else if the_public_vars.to_string() != "" && the_private_vars.to_string() != "" && the_protected_vars.to_string() == ""
		{
			new_vars.push_str(&the_public_vars.to_string());
			new_vars.push_str(" ");
			new_vars.push_str(&the_private_vars.to_string());
		}
		else if the_public_vars.to_string() != "" && the_private_vars.to_string() == "" && the_protected_vars.to_string() != ""
		{
			new_vars.push_str(&the_public_vars.to_string());
			new_vars.push_str(" ");
			new_vars.push_str(&the_protected_vars.to_string());
		}
		else if the_public_vars.to_string() != "" && the_private_vars.to_string() != "" && the_protected_vars.to_string() != ""
		{
			new_vars.push_str(&the_public_vars.to_string());
			new_vars.push_str(" ");
			new_vars.push_str(&the_private_vars.to_string());
			new_vars.push_str(" ");
			new_vars.push_str(&the_protected_vars.to_string());
		}
		else if the_public_vars.to_string() == "" && the_private_vars.to_string() != "" && the_protected_vars.to_string() != ""
		{
			new_vars.push_str(&the_private_vars.to_string());
			new_vars.push_str(" ");
			new_vars.push_str(&the_protected_vars.to_string());
		}

		the_complete.push_str(&gen_struct(&struct_name, &new_vars.to_string()));
		the_complete.push_str("\n");
	}
	the_complete.push_str("impl ");
	the_complete.push_str(&handle_names(&new_name));
	the_complete.push_str(" {\n");
	the_complete.push_str(&class_content);
	the_complete.push_str("}\n");

	unsafe
	{
		//layer 2 debugging
		if DEBUG_2
		{
			println!("{}[return]:>>>",tag_name);
			println!("{}\t{{",tag_name);
			println!("{}",the_complete);
			println!("{}\t}}",tag_name);
		}
	}

	return the_complete.to_string();
}

//method:
fn gen_method(the_tabs: &str, name: &str, the_content: &str) -> String
{
//	let debug_1 = DEBUG_1;
//	let debug_2 = DEBUG_2;

	let tag_name: String = "method".to_string();
	let mut the_last = false;
	let mut can_split = true;
	let mut assign_default = false;
	let new_tabs = [the_tabs,"\t"].concat();
	let mut the_complete = String::new();
	let new_name = after_split(name,":");
	let the_name: String;
	let mut return_var = String::from("the_return");
	let mut default_value = String::from("");
	let mut the_type = String::new();
	let mut old_type: String = "".to_string();
	let mut the_params = String::new();
	let mut method_content = String::new();
	let mut the_process = String::new();
	let mut passed_content = the_content.to_string();
	let mut the_other_content = String::from("");
	let mut new_content = String::from("");

	//method:(<type>)<name>
	if starts_with(&new_name,"(") && is_in(&new_name,")")
	{
		the_type = after_split(&before_split(&new_name,")"),"(");
		//get method name
		the_name = handle_names(&after_split(&new_name,")"));
		if is_in(&new_name,"-")
		{
			return_var = after_split(&the_type,"-");
			the_type = before_split(&the_type,"-");
		}

		old_type = the_type.to_string();

		default_value.push_str(&data_type(&the_type,true));
		//Converting data type to correct C++ type
		the_type = data_type(&the_type,false);
	}
	//method:<name>
	else
	{
		//get method name
		the_name = handle_names(&new_name.clone());
	}

	unsafe
	{
		//layer 1 debugging
		if DEBUG_1
		{
			println!("{}[Tag]:> {}",tag_name,the_name);
			println!("{}[Content]:> {}",tag_name,passed_content);
		}
	}

	while passed_content != ""
	{
		//params:
		if starts_with(&passed_content, "params") && the_params == ""
		{
			if is_in(&passed_content," ")
			{
				the_process.push_str(&before_split(&passed_content," "));
			}
			else
			{
				the_process = passed_content.clone();
			}
			the_params = gen_parameters(&the_process,"method");
		}
		//ignore content if calling a "method" or a "class"
		else if starts_with(&passed_content, "method:") || starts_with(&passed_content, "class:")
		{
			break;
		}
		else
		{
			//handle default return value
			if starts_with(&passed_content,"method-var:(")
			{
				let mut process_type: String = after_split(&passed_content,"(");
				process_type = before_split(&process_type,")");

				if starts_with(&passed_content,&["method-var:()",&return_var,"="].concat())
				{
					let old_tag: String = before_split(&passed_content,")");
					let old_value: String = after_split(&passed_content,")");
					passed_content = [&old_tag,&the_type,")",&old_value].concat();
					assign_default = true;
				}
				else if starts_with(&passed_content,&["method-var:(",&old_type,")",&return_var,"="].concat()) || starts_with(&passed_content,&["method-var:(",&the_type,")",&return_var,"="].concat()) || starts_with(&passed_content,&["method-var:(",&process_type,")",&return_var,"="].concat())
				{
					assign_default = true;
				}
			}

			//This is called when a called from the "class" method
			// EX: class:name method:first method:second
			if is_in(&passed_content," method:")
			{
				//Only account for the first method content
				let cmds: Vec<&str> = passed_content.split(" method:").collect();
				passed_content = cmds[0].to_string();
			}

			if starts_with(&passed_content, "method-") && is_in(&passed_content, " method-l")
			{
				unsafe
				{
					//layer 2 debugging
					if DEBUG_2
					{
						println!("{}[Content]:>> Starts with \"method-\" and contains \"method-\"",tag_name);
					}
				}

				let all: Vec<&str> = passed_content.split(" method-l").collect();

//				let mut no_more = false;
				for item in &all
				{
					if the_other_content.to_string() == ""
					{
						the_other_content.push_str(item);
					}
					else
					{
						if new_content == ""
						{
							new_content.push_str("method-l");
							new_content.push_str(item);
						}
						else
						{
							new_content.push_str(" method-l");
							new_content.push_str(item);
						}
//						no_more = true;
					}
				}
				can_split = false;
			}
			else
			{
				the_other_content = passed_content.clone();
				can_split = true;
			}

			unsafe
			{
				//layer 2 debugging
				if DEBUG_2
				{
					println!("{}[OtherContent]:>> {}",tag_name,the_other_content);
					println!("{}[NewContent]:>> {}",tag_name,new_content);
				}
			}

//			the_other_content = replace_tag(&the_other_content, "method-");

			let mut parse_content = String::from("");

			if ! starts_with(&the_other_content, "method-") && is_in(&the_other_content, " method-") || starts_with(&the_other_content, "method-") && is_in(&the_other_content, " method-s")
//			if is_in(&the_other_content," method-")
			{
				unsafe
				{
					//layer 2 debugging
					if DEBUG_2
					{
						println!("{}[Content]:>> Does not start with \"method-\" but it contains \"method-\"",tag_name);
					}
				}

				let cmds: Vec<&str> = the_other_content.split(" method-").collect();
				for item in &cmds
				{
					let corrected = replace_tag(&item, "method-",false).clone();

					unsafe
					{
						//layer 2 debugging
						if DEBUG_2
						{
							println!("{}[Corrected]:>> {}",tag_name,corrected);
						}
					}

					if starts_with(&corrected,"var:") || starts_with(&corrected,"stmt:")
					{
						if parse_content.to_string() == ""
						{
							parse_content.push_str(&corrected);
						}
						else
						{
							parse_content.push_str(" ");
							parse_content.push_str(&corrected);
						}

						if corrected == "stmt:newline" || corrected == "stmt:endline"
						{
							let mut auto_tabs = String::from("");
							unsafe
							{
								//layer 2 debugging
								if DEBUG_2
								{
									println!("{}[PareseContent]:>> {}",tag_name.to_string(),parse_content.to_string());
								}
							}

							if !starts_with(&corrected,"stmt:newline")
							{
								auto_tabs = handle_tabs("method",&new_tabs,&parse_content.to_string());
							}

							if auto_tabs.to_string() != ""
							{
								//Generate the loop content
								method_content.push_str(&gen_code(&new_tabs,&auto_tabs));
							}

							//process content
							method_content.push_str(&gen_code(&new_tabs,&parse_content.to_string()));
							parse_content = String::from("");
						}
					}
					else
					{
						let auto_tabs = handle_tabs("method",&new_tabs,&corrected);

						if auto_tabs != ""
						{
							//Generate the loop content
							method_content.push_str(&gen_code(&new_tabs,&auto_tabs));
						}

						//process content
						method_content.push_str(&gen_code(&new_tabs,&corrected));
					}
				}
			}
			else
			{
				let mut corrected = replace_tag(&the_other_content, "method-",false).clone();

				while starts_with(&corrected,"stmt:newline")
				{
					//Generate the method content
					method_content.push_str(&gen_code("",&before_split(&corrected," ")));
					corrected = after_split(&corrected," ");

					unsafe
					{
						//layer 2 debugging
						if DEBUG_2
						{
							println!("{}[Corrected]:>> {}",tag_name,the_complete.to_string());
						}
					}
				}

				unsafe
				{
					//layer 2 debugging
					if DEBUG_2
					{
						println!("{}[HandleTabs]:>>",tag_name);
						println!("{}\t{{",tag_name);
						println!("{}",the_complete.to_string());
						println!("{}\t}}",tag_name);
					}
				}

				let auto_tabs = handle_tabs("method",&new_tabs,&corrected);

				if auto_tabs != ""
				{
					//Generate the loop content
					method_content.push_str(&gen_code(&new_tabs,&auto_tabs));
				}

				//Generate the loop content
				method_content.push_str(&gen_code(&new_tabs,&corrected));
			}
			passed_content = new_content.clone();

			the_other_content = "".to_string();
			new_content = "".to_string();
		}

		if the_last == true
		{
			break;
		}

		if is_in(&passed_content," ")
		{
			if can_split == true
			{
				passed_content = after_split(&passed_content," ");
			}
		}
		else
		{
//			passed_content = "".to_string();
			the_last = true;
		}
	}

	if the_name == "main"
	{
		the_complete.push_str(the_tabs);
		the_complete.push_str("fn main()\n");
		the_complete.push_str(the_tabs);
		the_complete.push_str("{\n");
		if old_type == "cli"
		{
			the_complete.push_str(the_tabs);
			the_complete.push_str("\t");
			the_complete.push_str("let argv: Vec<String> = env::args().skip(1).collect();\n");
			the_complete.push_str(the_tabs);
			the_complete.push_str("\t");
			the_complete.push_str("let argc: usize = argv.len();\n");
		}
		the_complete.push_str(&method_content.to_string());
		the_complete.push_str("\n");
		the_complete.push_str(the_tabs);
		the_complete.push_str("}\n");
	}
	else
	{
		//build method based on content
		if the_type == "" || the_type == "void"
		{
			the_complete.push_str(the_tabs);
			the_complete.push_str("fn ");
//			println!("{}",the_name);
			the_complete.push_str(&handle_names(&the_name));
			the_complete.push_str("(");
			the_complete.push_str(&the_params);
			the_complete.push_str(")\n");
			the_complete.push_str(the_tabs);
			the_complete.push_str("{\n");
			the_complete.push_str(&method_content.to_string());
			the_complete.push_str("\n");
			the_complete.push_str(the_tabs);
			the_complete.push_str("}\n");
		}
		//class constructor
		else if the_type == "{}"
		{
			if ends_with(&method_content.to_string(),"\n")
			{
				the_complete.push_str(the_tabs);
				the_complete.push_str("fn ");
				the_complete.push_str(&handle_names(&the_name));
				the_complete.push_str("(");
				the_complete.push_str(&the_params);
				the_complete.push_str(")\n");
				the_complete.push_str(the_tabs);
				the_complete.push_str("{\n");
				the_complete.push_str(&method_content.to_string());
				the_complete.push_str(the_tabs);
				the_complete.push_str("}\n");
			}
			else
			{
				the_complete.push_str(the_tabs);
				the_complete.push_str("fn ");
				the_complete.push_str(&handle_names(&the_name));
				the_complete.push_str("(");
				the_complete.push_str(&the_params);
				the_complete.push_str(")\n");
				the_complete.push_str(the_tabs);
				the_complete.push_str("{\n");
				the_complete.push_str(&method_content.to_string());
				the_complete.push_str("\n");
				the_complete.push_str(the_tabs);
				the_complete.push_str("}\n");
			}
		}
		else
		{
			if default_value.to_string() == ""
			{
				the_complete.push_str(the_tabs);
				the_complete.push_str("fn ");
				the_complete.push_str(&handle_names(&the_name));
				the_complete.push_str("(");
				the_complete.push_str(&the_params);
				the_complete.push_str(") -> ");
				the_complete.push_str(&the_type);
				the_complete.push_str("\n");
				the_complete.push_str(the_tabs);
				the_complete.push_str("{\n");

				if assign_default == false
				{
					the_complete.push_str(the_tabs);
					the_complete.push_str("\tlet ");
					the_complete.push_str(&return_var);
					the_complete.push_str(": ");
					the_complete.push_str(&the_type);
					the_complete.push_str(";\n");
				}

				the_complete.push_str(&method_content.to_string());
				the_complete.push_str("\n");
				the_complete.push_str(the_tabs);
				the_complete.push_str("\treturn ");
				the_complete.push_str(&return_var);
				the_complete.push_str(";\n");
				the_complete.push_str(the_tabs);
				the_complete.push_str("}\n");
			}
			else
			{
				the_complete.push_str(the_tabs);
				the_complete.push_str("fn ");
				the_complete.push_str(&handle_names(&the_name));
				the_complete.push_str("(");
				the_complete.push_str(&the_params);
				the_complete.push_str(") -> ");
				the_complete.push_str(&the_type);
				the_complete.push_str("\n");
				the_complete.push_str(the_tabs);
				the_complete.push_str("{\n");

				if assign_default == false
				{
					the_complete.push_str(the_tabs);
					the_complete.push_str("\tlet ");
					the_complete.push_str(&return_var);
					the_complete.push_str(": ");
					the_complete.push_str(&the_type);
					the_complete.push_str(" = ");
					the_complete.push_str(&default_value.to_string());
					the_complete.push_str(";\n");
				}

				the_complete.push_str(&method_content.to_string());
				the_complete.push_str("\n");
				the_complete.push_str(the_tabs);
				the_complete.push_str("\treturn ");
				the_complete.push_str(&return_var);
				the_complete.push_str(";\n");
				the_complete.push_str(the_tabs);
				the_complete.push_str("}\n");
			}
		}
	}

	unsafe
	{
		//layer 2 debugging
		if DEBUG_2
		{
			println!("{}[return]:>>>",tag_name);
			println!("{}\t{{",tag_name);
			println!("{}",the_complete.to_string());
			println!("{}\t}}",tag_name);
		}
	}

	return the_complete.to_string();
}

//loop:
fn gen_loop(the_tabs: &str, the_kind_type: &str, the_content: &str) -> String
{
//	let debug_1 = DEBUG_1;
//	let debug_2 = DEBUG_2;

	let tag_name: String = "loop".to_string();
	let mut the_last = false;
	let new_tabs = [the_tabs,"\t"].concat();
	let mut new_kind: String = the_kind_type.to_string();
	let mut the_complete = String::new();
	let mut root_tag: String;
	let mut new_root_tag: String;
	let mut the_condition = String::from("");
	let mut loop_content = String::new();
	let mut new_content = String::new();
	let mut the_other_content = String::from("");
	let mut passed_content = the_content.to_string();

	//loop:<type>
	if starts_with(&new_kind,"loop:")
	{
		new_kind = after_split(&new_kind,":");
	}

	unsafe
	{
		//layer 1 debugging
		if DEBUG_1
		{
			println!("{}[Tag]:> {}",tag_name,new_kind);
			println!("{}[Content]:> {}",tag_name,passed_content);
		}
	}

	while passed_content != ""
	{
		passed_content = replace_tag(&passed_content, "loop-",false);
//		passed_content = replace_tag(&passed_content, "loop-",true);

		if starts_with(&passed_content, "condition:")
		{
			if is_in(&passed_content," ")
			{
				the_condition = before_split(&passed_content," ");
				passed_content = after_split(&passed_content," ");
			}
			else
			{
				the_condition = passed_content.clone();
			}

			if new_kind != "do-while"
			{
				the_condition = gen_conditions(&the_condition);
			}
		}

		//nest-<type> <other content>
		//{or}
		//<other content> nest-<type>
		if !starts_with(&passed_content, "nest-") && is_in(&passed_content," nest-")
		{
			//This section is meant to make sure the recursion is handled correctly
			//The nested loops and logic statements are split accordingly

			//split string wherever a " nest-" is located
			//ALL "nest-" are ignored...notice there is no space before the "nest-"
			let cmds: Vec<&str> = passed_content.split(" nest-").collect();
			let mut lp = 0;
			for item in &cmds
			{
				//This content will be processed as content for loop
				if lp == 0
				{
					//nest-<type>
					//{or}
					//<other content>
					the_other_content = item.to_string();
				}
				//The remaining content is for the next loop
				//nest-<type> <other content> nest-<type> <other content>
				else if lp == 1
				{
					new_content.push_str("nest-");
					new_content.push_str(item);
				}
				else
				{
					new_content.push_str(" nest-");
					new_content.push_str(item);
				}
				lp += 1;
			}

			let auto_tabs = handle_tabs("loop",&new_tabs,&the_other_content);

			if auto_tabs != ""
			{
				//Generate the loop content
				loop_content.push_str(&gen_code(&new_tabs,&auto_tabs));
//				auto_tabs = "".to_string();
			}

			//Generate the loop content
			loop_content.push_str(&gen_code(&new_tabs,&the_other_content));
			//The remaning content gets processed
			passed_content = new_content.to_string();
			//reset old and new content
			the_other_content = "".to_string();
			new_content = "".to_string();
		}

		//stop recursive loop if the next element is a "method" or a "class"
		if starts_with(&passed_content, "method:") || starts_with(&passed_content, "class:")
		{
			break;
		}
		//nest-<type>
		else if starts_with(&passed_content, "nest-")
		{
			let mut parent_content = String::from("");
			//"nest-loop" becomes ["nest-", "oop"]
			//{or}
			//"nest-logic" becomes "nest-", "ogic"]
			root_tag = before_split(&passed_content,"l");
			new_root_tag = [" ",&root_tag,"l"].concat();
			//check of " nest-l" is in content
			if is_in(&passed_content,&new_root_tag)
			{
				//This section is meant to separate the "nest-loop" from the "nest-logic"
				//loops won't process logic and vise versa

				//split string wherever a " nest-l" is located
				//ALL "nest-l" are ignored...notice there is no space before the "nest-l"
				let cmds: Vec<&str> = passed_content.split(&new_root_tag).collect();
				let mut lp = 0;
				for item in &cmds
				{
					if lp == 0
					{
						the_other_content = item.to_string();
					}
					else
					{
						if new_content == ""
						{
							new_content.push_str(&root_tag);
							new_content.push_str("l");
							new_content.push_str(item);
						}
						else
						{
							new_content.push_str(" ");
							new_content.push_str(&root_tag);
							new_content.push_str("l");
							new_content.push_str(item);
						}
					}
					lp += 1;
				}
			}

			//no " nest-l" found
			else
			{
				the_other_content = passed_content.to_string();
			}

			passed_content = new_content.to_string();
//			new_content = "".to_string();

			//"nest-loop" and "nest-nest-loop" becomes "loop"
			while starts_with(&the_other_content, "nest-")
			{
				the_other_content = after_split(&the_other_content,"-");
			}
//			loop_content.push_str(&gen_code(&new_tabs,&the_other_content));

			//handle the content if the first tag is a stmt: or var:
			if starts_with(&the_other_content, "stmt:") || starts_with(&the_other_content, "var:") && is_in(&the_other_content," ")
			{
				let cmds: Vec<&str> = the_other_content.split(" ").collect();
				let mut more_new_content = String::from("");
				let mut more_the_other_content = String::from("");
				for item in &cmds
				{
					//as long as the beginning of the tag is stmt:, var:, or params: make sure to build the non-loop/logic tags
					if is_in(item,"stmt:") || is_in(item,"var:") || is_in(item,"params:") && new_content.to_string() == ""
					{
						if more_the_other_content.to_string() == ""
						{
							more_the_other_content.push_str(item);
						}
						else
						{
							more_the_other_content.push_str(" ");
							more_the_other_content.push_str(item);
						}
					}
					//build the rest of the content
					else
					{
						if more_new_content.to_string() == ""
						{
							more_new_content.push_str(item);
						}
						else
						{
							more_new_content.push_str(" ");
							more_new_content.push_str(item);
						}
					}
				}

				the_other_content = more_the_other_content.to_string();
				new_content = more_new_content.to_string();

				let auto_tabs = handle_tabs("loop",&new_tabs,&the_other_content);

				if auto_tabs != ""
				{
					//Generate the loop content
					loop_content.push_str(&gen_code(&new_tabs,&auto_tabs));
//					auto_tabs = "".to_string();
				}

				//processes all the statements before a loop/logic
				loop_content.push_str(&gen_code(&new_tabs,&the_other_content));

				//Lets group the nested tages one more time...I am not sure how to avoide this being done again
				if starts_with(&new_content, "nest-")
				{
					root_tag = before_split(&new_content,"l");
					new_root_tag = [" ",&root_tag,"l"].concat();
					if is_in(&new_content,&new_root_tag)
					{
						let other_tag = [" ",&new_root_tag,"l"].concat();
						//split up the loops and logic accordingly
						let cmds: Vec<&str> = new_content.split(&other_tag).collect();
						let mut new_content = String::new();
						let end = len_a(&cmds);
						let mut lp = 0;
						while lp != end
						{
							if lp == 0
							{
								the_other_content = String::from(cmds[lp]);
								//remove all nest-
								while starts_with(&the_other_content, "nest-")
								{
									the_other_content = after_split(&the_other_content,"-");
								}

								let auto_tabs = handle_tabs("loop",&new_tabs,&the_other_content);

								if auto_tabs != ""
								{
									loop_content.push_str(&gen_code(&new_tabs,&auto_tabs));
//									auto_tabs = "".to_string();
								}

								//process loop/logic
								loop_content.push_str(&gen_code(&new_tabs,&the_other_content));
							}
							else
							{
								if new_content.to_string() == ""
								{
									new_content.push_str(&root_tag);
									new_content.push_str("l");
									new_content.push_str(&cmds[lp]);
								}
								else
								{
									new_content.push_str(" ");
									new_content.push_str(&root_tag);
									new_content.push_str("l");
									new_content.push_str(&cmds[lp]);
								}
							}
							lp += 1;
						}
					}

					while starts_with(&new_content, "nest-")
					{
						new_content = String::from(&after_split(&new_content,"-"));
					}

					let auto_tabs = handle_tabs("loop",&new_tabs,&new_content);

					if auto_tabs != ""
					{
						loop_content.push_str(&gen_code(&new_tabs,&auto_tabs));
//						auto_tabs = "".to_string();
					}

					//process the remaining nest-loop/logic
					loop_content.push_str(&gen_code(&new_tabs,&new_content));
				}
			}
			//just process as is
			else
			{
				if is_in(&the_other_content," parent-")
				{
					//examine each tag
					let parent: Vec<&str> = the_other_content.split(" parent-").collect();
					let mut new_the_other_content = String::from("");
					let pend = len_a(&parent);
					let mut plp = 0;
					while plp != pend
					{
						if plp == 0 || starts_with(parent[plp],"<-") || starts_with(parent[plp],"<<")
						{
							if new_the_other_content == ""
							{
								new_the_other_content = String::from(parent[plp]);
							}
							else
							{
								new_the_other_content.push_str(" ");
								new_the_other_content.push_str(&translate_tag(&parent[plp]));
							}
						}
						else
						{
							if parent_content == ""
							{
								parent_content = String::from(&translate_tag(&parent[plp]));
							}
							else
							{
								parent_content.push_str(" ");
								parent_content.push_str(&translate_tag(&parent[plp]));
							}
						}
						plp += 1;
					}
					parent_content = String::from(&replace_tag(&parent_content, "logic-",false));
					the_other_content = new_the_other_content;
				}

				let auto_tabs = handle_tabs("loop",&new_tabs,&the_other_content);
				if auto_tabs != ""
				{
					loop_content.push_str(&gen_code(&new_tabs,&auto_tabs));
//					auto_tabs = "".to_string();
				}

				loop_content.push_str(&gen_code(&new_tabs,&the_other_content));
			}

			//process parent content
			if parent_content != ""
			{

				let auto_tabs = handle_tabs("loop",&new_tabs,&parent_content);
				if auto_tabs != ""
				{
					loop_content.push_str(&gen_code(&new_tabs,&auto_tabs));
//					auto_tabs = "".to_string();
				}

				loop_content.push_str(&gen_code(&new_tabs,&parent_content));
				//parent_content = String::from("");
			}
			//clear new content
			new_content = "".to_string();
		}
		else if starts_with(&passed_content, "var:") || starts_with(&passed_content, "stmt:")
		{
//			passed_content = replace_tag(&passed_content, "loop-",true);

			let auto_tabs = handle_tabs("loop",&new_tabs,&passed_content);
			if auto_tabs != ""
			{
				loop_content.push_str(&gen_code(&new_tabs,&auto_tabs));
//				auto_tabs = "".to_string();
			}

			loop_content.push_str(&gen_code(&new_tabs,&passed_content));
			passed_content = "".to_string();
		}
		else
		{
			passed_content = "".to_string();
		}

		if the_last
		{
			break;
		}

		if !is_in(&passed_content," ")
		{
			the_last = true;
		}
	}

	//loop:for
	if new_kind == "for"
	{
		the_complete.push_str(the_tabs);
		the_complete.push_str("for ");
		the_complete.push_str(&the_condition);
		the_complete.push_str("\n");
		the_complete.push_str(the_tabs);
		the_complete.push_str("{\n");
		the_complete.push_str(&loop_content);
		the_complete.push_str(the_tabs);
		the_complete.push_str("}\n");
	}
	//loop:do-while
	else if new_kind == "do-while"
	{
//		let escape_loop = ["loop-nest-logic:if logic-condition:",&the_condition," logic-stmt:break logic-stmt:endline"].concat();
		let escape_loop = ["logic:if logic-",&the_condition," logic-stmt:break stmt:endline"].concat();

		the_complete.push_str(the_tabs);
		the_complete.push_str("loop\n");
		the_complete.push_str(the_tabs);
		the_complete.push_str("{\n");
		the_complete.push_str(&loop_content);
		the_complete.push_str("\n");
		the_complete.push_str(&gen_code(&new_tabs,&escape_loop));
		the_complete.push_str(the_tabs);
		the_complete.push_str("}\n");
//		the_complete.push_str(the_tabs);
//		the_complete.push_str("while ");
//		the_complete.push_str(&the_condition);
//		the_complete.push_str(";\n");

/*
		the_complete.push_str(the_tabs);
		the_complete.push_str("do\n");
		the_complete.push_str(the_tabs);
		the_complete.push_str("{\n");
		the_complete.push_str(&loop_content);
		the_complete.push_str(the_tabs);
		the_complete.push_str("}\n");
		the_complete.push_str(the_tabs);
		the_complete.push_str("while ");
		the_complete.push_str(&the_condition);
		the_complete.push_str(";\n");
*/
	}
	//loop:while
	else if new_kind == "while"
	{
		the_complete.push_str(the_tabs);
		the_complete.push_str("while ");
		the_complete.push_str(&the_condition);
		the_complete.push_str("\n");
		the_complete.push_str(the_tabs);
		the_complete.push_str("{\n");
		the_complete.push_str(&loop_content);
		the_complete.push_str(the_tabs);
		the_complete.push_str("}\n");
	}
	//loop:
	else
	{
		the_complete.push_str(the_tabs);
		the_complete.push_str("loop\n{\n");
		the_complete.push_str(&loop_content);
		the_complete.push_str(the_tabs);
		the_complete.push_str("}\n");
	}

	unsafe
	{
		//layer 2 debugging
		if DEBUG_2
		{
			println!("{}[return]:>>>",tag_name);
			println!("{}\t{{",tag_name);
			println!("{}",the_complete);
			println!("{}\t{{",tag_name);
		}
	}

	return the_complete;
}


//logic:
fn gen_logic(the_tabs: &str, the_kind_type: &str, the_content: &str) -> String
{
//	let debug_1 = DEBUG_1;
//	let debug_2 = DEBUG_2;

	let tag_name: String = "logic".to_string();
	let mut the_last = false;
	let new_tabs = [the_tabs,"\t"].concat();
	let mut new_kind: String = the_kind_type.to_string();
	let mut the_complete = String::new();
	let mut root_tag: String;
	let mut new_root_tag: String;
	let mut the_condition = String::from("");
	let mut logic_content = String::new();
	let mut new_content = String::new();
	let mut the_other_content = String::from("");
	let mut passed_content = the_content.to_string();

	if starts_with(&new_kind,"logic:")
	{
		new_kind = after_split(&new_kind,":");
	}

	unsafe
	{
		//layer 1 debugging
		if DEBUG_1
		{
			println!("{}[Tag]:> {}",tag_name,new_kind);
			println!("{}[Content]:> {}",tag_name,passed_content);
		}
	}

	while passed_content != ""
	{
		passed_content = replace_tag(&passed_content, "logic-",false);
//		passed_content = replace_tag(&passed_content, "logic-",true);

		if starts_with(&passed_content, "condition:")
		{
			if is_in(&passed_content," ")
			{
				the_condition = before_split(&passed_content," ");
				passed_content = after_split(&passed_content," ");
			}
			else
			{
				the_condition = passed_content.clone();
			}
			the_condition = gen_conditions(&the_condition);
		}

		//nest-<type> <other content>
		//{or}
		//<other content> nest-<type>
		if !starts_with(&passed_content, "nest-") && is_in(&passed_content," nest-")
		{
			//This section is meant to make sure the recursion is handled correctly
			//The nested loops and logic statements are split accordingly

			//split string wherever a " nest-" is located
			//ALL "nest-" are ignored...notice there is no space before the "nest-"
			let cmds: Vec<&str> = passed_content.split(" nest-").collect();
			let mut lp = 0;
			for item in &cmds
			{
				//This content will be processed as content for loop
				if lp == 0
				{
					//nest-<type>
					//{or}
					//<other content>
					the_other_content = item.to_string();
				}
				//The remaining content is for the next loop
				//nest-<type> <other content> nest-<type> <other content>
				else if lp == 1
				{
					new_content = String::from("nest-");
					new_content.push_str(item);
				}
				else
				{
					new_content.push_str(" nest-");
					new_content.push_str(item);
				}
				lp += 1;
			}

			let auto_tabs = handle_tabs("logic",&new_tabs,&the_other_content);

			if auto_tabs != ""
			{
				//Generate the loop content
				logic_content.push_str(&gen_code(&new_tabs,&auto_tabs));
//				auto_tabs = "".to_string();
			}

			//Generate the loop content
			logic_content.push_str(&gen_code(&new_tabs,&the_other_content));
			//The remaning content gets processed
			passed_content = new_content.to_string();
			//reset old and new content
			the_other_content = "".to_string();
			new_content = "".to_string();
		}

		//stop recursive loop if the next element is a "method" or a "class"
		if starts_with(&passed_content, "method:") || starts_with(&passed_content, "class:")
		{
			break;
		}
		//nest-<type>
		else if starts_with(&passed_content, "nest-")
		{
			let mut parent_content = String::from("");
			//"nest-loop" becomes ["nest-", "oop"]
			//{or}
			//"nest-logic" becomes "nest-", "ogic"]
			root_tag = before_split(&passed_content,"l");
			new_root_tag = [" ",&root_tag,"l"].concat();
			//check of " nest-l" is in content
			if is_in(&passed_content,&new_root_tag)
			{
				//This section is meant to separate the "nest-loop" from the "nest-logic"
				//loops won't process logic and vise versa

				//split string wherever a " nest-l" is located
				//ALL "nest-l" are ignored...notice there is no space before the "nest-l"
				let cmds: Vec<&str> = passed_content.split(&new_root_tag).collect();
				let mut lp = 0;
				for item in &cmds
				{
					if lp == 0
					{
						the_other_content = item.to_string();
					}
					else
					{
						if new_content == ""
						{
							new_content.push_str(&root_tag);
							new_content.push_str("l");
							new_content.push_str(item);
						}
						else
						{
							new_content.push_str(" ");
							new_content.push_str(&root_tag);
							new_content.push_str("l");
							new_content.push_str(item);
						}
					}
					lp += 1;
				}
			}

			//no " nest-l" found
			else
			{
				the_other_content = passed_content.to_string();
			}

			passed_content = new_content.to_string();
//			new_content = "".to_string();

			//"nest-loop" and "nest-nest-loop" becomes "loop"
			while starts_with(&the_other_content, "nest-")
			{
				the_other_content = after_split(&the_other_content,"-");
			}
//			logic_content.push_str(&gen_code(&new_tabs,&the_other_content));

			//handle the content if the first tag is a stmt: or var:
			if starts_with(&the_other_content, "stmt:") || starts_with(&the_other_content, "var:") && is_in(&the_other_content," ")
			{
				let cmds: Vec<&str> = the_other_content.split(" ").collect();
				let mut more_new_content = String::new();
				let mut more_the_other_content = String::from("");
				for item in &cmds
				{
					//as long as the beginning of the tag is stmt:, var:, or params: make sure to build the non-loop/logic tags
					if is_in(item,"stmt:") || is_in(item,"var:") || is_in(item,"params:") && new_content.to_string() == ""
					{
						if more_the_other_content.to_string() == ""
						{
							more_the_other_content.push_str(item);
						}
						else
						{
							more_the_other_content.push_str(" ");
							more_the_other_content.push_str(item);
						}
					}
					//build the rest of the content
					else
					{
						if more_new_content.to_string() == ""
						{
							more_new_content.push_str(item);
						}
						else
						{
							more_new_content.push_str(" ");
							more_new_content.push_str(item);
						}
					}
				}

				the_other_content = more_the_other_content.to_string();
				new_content = more_new_content.to_string();

				let auto_tabs = handle_tabs("logic",&new_tabs,&the_other_content);
				if auto_tabs != ""
				{
					//Generate the loop content
					logic_content.push_str(&gen_code(&new_tabs,&auto_tabs));
//					auto_tabs = "".to_string();
				}

				//processes all the statements before a loop/logic
				logic_content.push_str(&gen_code(&new_tabs,&the_other_content));

				//Lets group the nested tages one more time...I am not sure how to avoide this being done again
				if starts_with(&new_content, "nest-")
				{
					root_tag = before_split(&new_content,"l");
					new_root_tag = [" ",&root_tag,"l"].concat();
					if is_in(&new_content,&new_root_tag)
					{
						let other_tag = [" ",&new_root_tag,"l"].concat();
						//split up the loops and logic accordingly
						let cmds: Vec<&str> = new_content.split(&other_tag).collect();
						let mut new_content = String::new();
						let end = len_a(&cmds);
						let mut lp = 0;
						while lp != end
						{
							if lp == 0
							{
								the_other_content = String::from(cmds[lp]);
								//remove all nest-
								while starts_with(&the_other_content, "nest-")
								{
									the_other_content = after_split(&the_other_content,"-");
								}
								//process loop/logic
								logic_content.push_str(&gen_code(&new_tabs,&the_other_content));
							}
							else
							{
								if new_content.to_string() == ""
								{
									new_content.push_str(&root_tag);
									new_content.push_str("l");
									new_content.push_str(&cmds[lp]);
								}
								else
								{
									new_content.push_str(" ");
									new_content.push_str(&root_tag);
									new_content.push_str("l");
									new_content.push_str(&cmds[lp]);
								}
							}
							lp += 1;
						}
					}

					while starts_with(&new_content, "nest-")
					{
						new_content = String::from(&after_split(&new_content,"-"));
					}

					//process the remaining nest-loop/logic
					let auto_tabs = handle_tabs("logic",&new_tabs,&new_content);
					if auto_tabs != ""
					{
						logic_content.push_str(&gen_code(&new_tabs,&auto_tabs));
//						auto_tabs = "".to_string();
					}
					//process the remaining nest-loop/logic
					logic_content.push_str(&gen_code(&new_tabs,&new_content));
				}
			}
			//just process as is
			else
			{
				if is_in(&the_other_content," parent-")
				{
					//examine each tag
					let parent: Vec<&str> = the_other_content.split(" parent-").collect();
					let mut new_the_other_content = String::from("");
					let pend = len_a(&parent);
					let mut plp = 0;
					while plp != pend
					{
						if plp == 0 || starts_with(parent[plp],"<-") || starts_with(parent[plp],"<<")
						{
							if new_the_other_content == ""
							{
								new_the_other_content = String::from(parent[plp]);
							}
							else
							{
								new_the_other_content.push_str(" ");
								new_the_other_content.push_str(&translate_tag(&parent[plp]));
							}
						}
						else
						{
							if parent_content == ""
							{
								parent_content = String::from(&translate_tag(&parent[plp]));
							}
							else
							{
								parent_content.push_str(" ");
								parent_content.push_str(&translate_tag(&parent[plp]));
							}
						}
						plp += 1;
					}
					parent_content = String::from(&replace_tag(&parent_content, "logic-",false));
					the_other_content = new_the_other_content;
				}

				//process the remaining nest-loop/logic
				let auto_tabs = handle_tabs("logic",&new_tabs,&the_other_content);
				if auto_tabs != ""
				{
					logic_content.push_str(&gen_code(&new_tabs,&auto_tabs));
//					auto_tabs = "".to_string();
				}

				logic_content.push_str(&gen_code(&new_tabs,&the_other_content));
			}
			//process parent content
			if parent_content != ""
			{

				//process the remaining nest-loop/logic
				let auto_tabs = handle_tabs("logic",&new_tabs,&parent_content);
				if auto_tabs != ""
				{
					logic_content.push_str(&gen_code(&new_tabs,&auto_tabs));
//					auto_tabs = "".to_string();
				}

				logic_content.push_str(&gen_code(&new_tabs,&parent_content));
				//parent_content = String::from("");
			}

			//clear new content
			new_content = "".to_string();
		}
		else if starts_with(&passed_content, "var:") || starts_with(&passed_content, "stmt:")
		{
//			passed_content = replace_tag(&passed_content, "logic-",true);

			let auto_tabs = handle_tabs("logic",&new_tabs,&passed_content);
			if auto_tabs != ""
			{
				logic_content.push_str(&gen_code(&new_tabs,&auto_tabs));
//				auto_tabs = "".to_string();
			}

			logic_content.push_str(&gen_code(&new_tabs,&passed_content));
			passed_content = "".to_string();
		}
		else
		{
			passed_content = "".to_string();
		}

		if the_last
		{
			break;
		}

		if !is_in(&passed_content," ")
		{
			the_last = true;
		}
	}

	if new_kind == "if"
	{
		the_complete.push_str(the_tabs);
		the_complete.push_str("if ");
		the_complete.push_str(&the_condition);
		the_complete.push_str("\n");
		the_complete.push_str(the_tabs);
		the_complete.push_str("{\n");
		the_complete.push_str(&logic_content);
		the_complete.push_str(the_tabs);
		the_complete.push_str("}\n");
	}
	else if new_kind == "else-if"
	{
		the_complete.push_str(the_tabs);
		the_complete.push_str("else if ");
		the_complete.push_str(&the_condition);
		the_complete.push_str("\n");
		the_complete.push_str(the_tabs);
		the_complete.push_str("{\n");
		the_complete.push_str(&logic_content);
		the_complete.push_str(the_tabs);
		the_complete.push_str("}\n");
	}
	else if new_kind == "else"
	{
		the_complete.push_str(the_tabs);
		the_complete.push_str("else\n");
		the_complete.push_str(the_tabs);
		the_complete.push_str("{\n");
		the_complete.push_str(&logic_content);
		the_complete.push_str(the_tabs);
		the_complete.push_str("}\n");

	}
	else if new_kind == "case"
	{
		the_complete.push_str(the_tabs);
		the_complete.push_str(&the_condition);
		the_complete.push_str(" => code,\n");
	}
	else if new_kind == "default"
	{
		the_complete.push_str(the_tabs);
		the_complete.push_str(&the_condition);
		the_complete.push_str("_ => code,\n");
	}
	else if new_kind == "switch"
	{
		the_complete.push_str(the_tabs);
		the_complete.push_str("match ");
		the_complete.push_str(&the_condition);
		the_complete.push_str(" {\n");
		the_complete.push_str(&logic_content);
//		the_complete.push_str(the_tabs);
//		the_complete.push_str("\t_ => code,\n");
		the_complete.push_str(the_tabs);
		the_complete.push_str("}\n");
	}

	unsafe
	{
		//layer 2 debugging
		if DEBUG_2
		{
			println!("{}[return]:>>>",tag_name);
			println!("{}\t{{",tag_name);
			println!("{}",the_complete);
			println!("{}\t}}",tag_name);
		}
	}

	return the_complete;
}

//stmt:
fn gen_statements(the_tabs: &str, the_kind_type: &str, the_content: &str) -> String
{
	let tag_name: String = "stmt".to_string();
	let mut the_last = false;
	let mut new_kind = the_kind_type.to_string();
	let mut the_complete = String::new();
	let mut statement_content = String::new();
	let mut the_other_content: String;
	let the_name: String;
	let mut name = String::from("");
	let mut the_process: String;
	let mut the_params = String::from("");
	let mut passed_content = the_content.to_string();

	if starts_with(&new_kind, "stmt:")
	{
		new_kind = after_split(&new_kind,":");
	}

	unsafe
	{
		//layer 1 debugging
		if DEBUG_1
		{
			println!("{}[Tag]:> {}",tag_name,new_kind);
			println!("{}[Content]:> {}",tag_name,passed_content);
		}
	}

	if !starts_with(&new_kind, "\"") && is_in(&new_kind,"-")
	{
//		the_name = handle_names(&before_split(&new_kind,"-"));
		the_name = before_split(&new_kind,"-");
//		name = handle_names(&after_split(&new_kind,"-"));
		name = after_split(&new_kind,"-");
	}
	else
	{
		the_name = new_kind.to_string();
	}

	while passed_content != ""
	{
		//This handles the parameters of the statements
		if starts_with(&passed_content, "params") && the_params == ""
		{
			if is_in(&passed_content," ")
			{
				the_process = before_split(&passed_content," ");
			}
			else
			{
				the_process = passed_content.clone();
			}
			the_params = gen_parameters(&the_process,"stmt");

			if is_in(&the_params,"(-spc)")
			{
				the_params = replace_all(&the_params, "(-spc)"," ");
			}
		}

		if the_last
		{
			break;
		}

		while starts_with(&passed_content, "nest-")
		{
			passed_content = after_split(&passed_content,"-");
		}

		if !is_in(&passed_content," ")
		{
			statement_content.push_str(&gen_code(the_tabs,&passed_content));
			the_last = true;
		}
		else
		{
			the_other_content = before_split(&passed_content," ");
			passed_content = after_split(&passed_content," ");
			if starts_with(&passed_content, "params:")
			{
				let mut newer_other_content = String::from("");
				newer_other_content.push_str(&the_other_content);
				newer_other_content.push_str(" ");
				newer_other_content.push_str(&before_split(&passed_content," "));
				the_other_content = newer_other_content.to_string();
				passed_content = after_split(&passed_content," ");
			}

			if starts_with(&the_other_content,"loop:") && passed_content != "" || starts_with(&the_other_content,"logic:") && passed_content != ""
			{
				let mut newer_other_content = String::from("");
				newer_other_content.push_str(&the_other_content);
				newer_other_content.push_str(" ");
				newer_other_content.push_str(&passed_content);
				the_other_content = newer_other_content.to_string();
			}


			statement_content.push_str(&gen_code(the_tabs,&the_other_content));

			if &the_other_content == "stmt:endline"
			{
				let auto_tabs = handle_tabs("statements",the_tabs,&passed_content);

				if auto_tabs != ""
				{
					statement_content.push_str(&gen_code(the_tabs,&auto_tabs));
//					auto_tabs = "".to_string();
				}
			}
		}
	}

	//Pull Vector or Array Type
	if starts_with(&new_kind,"<") && is_in(&new_kind,">")
	{
		let mut var_type = before_split(&new_kind,">");
		var_type = after_split(&var_type,"<");
		var_type = before_split(&var_type,":");

		unsafe
		{
			//layer 2 debugging
			if DEBUG_2
			{
				println!("{}[VarType]:> {}",tag_name,var_type);
			}
		}

		var_type = data_type(&var_type,false);

		//vector or array
		let mut v_or_a = after_split(&new_kind,":");
		v_or_a = before_split(&v_or_a,">");

		//name of array
		name = after_split(&new_kind,">");

//		if starts_with(&name,":")
		if is_in(&name,":")
		{
//			let the_value = after_split(&after_split(&name,":"),":");
			let the_value = after_split(&name,":");
			name = before_split(&name,":");
			let new_value = ["stmt:",&the_value].concat();
			the_complete.push_str(&gen_vect_and_array(&name, &var_type, &v_or_a, "statement",&gen_code("",&translate_tag(&new_value))));
			the_complete.push_str(&statement_content);
		}
		else
		{
			the_complete.push_str(&gen_vect_and_array(&the_name, &var_type, &v_or_a, "statement",""));
			the_complete.push_str(&statement_content);
		}
/*
		TheKindType = "";
		TheName = "";
		Name = "";
		VarType = "";
*/
	}
	else if the_name == "method"
	{
//		the_complete.push_str(&name);
		the_complete.push_str(&handle_names(&name));
		the_complete.push_str("(");
		the_complete.push_str(&the_params);
		the_complete.push_str(")");
		the_complete.push_str(&statement_content);
	}
	else if the_name == "endline"
	{
		the_complete.push_str(";\n");
		the_complete.push_str(&statement_content);
	}
	else if the_name == "newline"
	{
		the_complete.push_str("\n");
		the_complete.push_str(&statement_content);
	}
	else if the_name == "tab"
	{
		the_complete.push_str("\t");
		the_complete.push_str(&statement_content);
	}
	else
	{
		if starts_with(&the_name,"\"") && ends_with(&the_name,"\"")
		{
			the_complete.push_str(&the_name);
			the_complete.push_str(".to_string()");
		}
		else
		{
			the_complete.push_str(&the_name);
			the_complete.push_str(&statement_content);
		}
	}

	unsafe
	{
		//layer 2 debugging
		if DEBUG_2
		{
			println!("{}[return]:>>>",tag_name);
			println!("{}\t{{",tag_name);
			println!("{}",the_complete);
			println!("{}\t}}",tag_name);
		}
	}

	return the_complete;
}

//var:
fn gen_variables(the_tabs: &str, the_kind_type: &str, the_content: &str) -> String
{
	let tag_name: String = "var".to_string();
	let mut no_add = false;
	let mut the_last = false;
	let mut make_equal = false;
	let mut new_kind = the_kind_type.to_string();
	let mut new_var = String::new();
//	let the_type: String;
	let mut the_name = String::from("");
	let mut var_type = String::from("");
	let mut the_value = String::from("");
//	let the_new_content = String::new();
	let mut variable_content = String::new();
//	let mut the_other_content = String::from("");
	let mut the_other_content: String;
	let mut passed_content = the_content.to_string();

	if starts_with(&new_kind, "var:")
	{
		new_kind = after_split(&new_kind,":");
		new_kind = handle_names(&new_kind);
	}

	unsafe
	{
		//layer 1 debugging
		if DEBUG_1
		{
			println!("{}[Tag]:> {}",tag_name,new_kind);
			println!("{}[Content]:> {}",tag_name,passed_content);
		}
	}

	while passed_content != ""
	{
		if the_last
		{
			break;
		}

		while starts_with(&passed_content, "nest-")
		{
			passed_content = after_split(&passed_content,"-");
		}

		if !is_in(&passed_content," ")
		{
			variable_content.push_str(&gen_code(the_tabs,&passed_content));
			the_last = true;
		}
		else
		{
			the_other_content = before_split(&passed_content," ");
			passed_content = after_split(&passed_content," ");
			if starts_with(&passed_content, "params:")
			{
				let mut newer_other_content = String::from("");
				newer_other_content.push_str(&the_other_content);
				newer_other_content.push_str(" ");
				newer_other_content.push_str(&before_split(&passed_content," "));
				the_other_content = newer_other_content.to_string();
				passed_content = after_split(&passed_content," ");
			}

			if starts_with(&the_other_content,"loop:") && passed_content != "" || starts_with(&the_other_content,"logic:") && passed_content != ""
			{
				let mut newer_other_content = String::from("");
				newer_other_content.push_str(&the_other_content);
				newer_other_content.push_str(" ");
				newer_other_content.push_str(&passed_content);
				the_other_content = newer_other_content.to_string();
				passed_content = "".to_string();
			}
			variable_content.push_str(&gen_code(the_tabs,&the_other_content));

			if &the_other_content.to_string() == "stmt:endline"
			{
				let auto_tabs = handle_tabs("variables",the_tabs,&passed_content);

				if auto_tabs != ""
				{
					variable_content.push_str(&gen_code(the_tabs,&auto_tabs));
//					auto_tabs = "".to_string();
				}
			}

		}
	}

	//Pull Variable Type
	if starts_with(&new_kind,"(") && is_in(&new_kind,")")
	{
		var_type = String::from(&data_type(&after_split(&before_split(&new_kind,")"),"("),false));
		new_kind = after_split(&new_kind,")");
		the_name = String::from(&new_kind.clone());
	}
	//Pull Vector or Array Type
	else if starts_with(&new_kind,"<") && is_in(&new_kind,">")
	{
//		let mut the_value: String = "".to_string();
//		let mut v_or_a: String = "".to_string();

		var_type = before_split(&new_kind,">");
		var_type = after_split(&var_type,"<");
		var_type = before_split(&var_type,":");

		unsafe
		{
			//layer 2 debugging
			if DEBUG_2
			{
				println!("{}[var_type]:> {}",tag_name,var_type);
			}
		}

		var_type = data_type(&var_type,false);

		let mut v_or_a: String = after_split(&new_kind,":");
		v_or_a = before_split(&v_or_a,">");

		//name of array
		the_name = after_split(&new_kind,">");

		if starts_with(&the_name,":")
		{
			the_name = after_split(&the_name,":");
			new_var.push_str(&gen_vect_and_array(&the_name, &var_type, &v_or_a, "variable",&gen_code("",&translate_tag(&after_split(&the_name,":")))));
		}
		else if is_in(&the_name,":")
		{
			the_value = after_split(&the_name,":");
			the_name = before_split(&the_name,":");
//			new_var.push_str(&gen_vect_and_array(&the_name, &var_type, &v_or_a, "variable",&gen_code("",&translate_tag(&after_split(&the_name,":")))));
			new_var.push_str(&gen_vect_and_array(&the_name, &var_type, &v_or_a, "variable",&the_value));
		}
		else
		{
			new_var.push_str(&gen_vect_and_array(&the_name, &var_type, &v_or_a, "variable",""));
		}
		
		no_add = true;
	}

	//Assign Value
	if is_in(&new_kind,"=") && new_kind != "=" 
	{
		make_equal = true;
		the_name = before_split(&new_kind,"=");
		the_value = after_split(&new_kind,"=");
	}

	if var_type != "" && var_type != "auto" && no_add == false
	{
		new_var.push_str("let ");
		new_var.push_str("mut ");
		new_var.push_str(&the_name);
		new_var.push_str(": ");
		new_var.push_str(&var_type);
	}
	else if var_type != "" && var_type == "auto" && no_add == false
	{
		new_var.push_str("let ");
		new_var.push_str("mut ");
		new_var.push_str(&the_name);
//		new_var.push_str(": ");
//		new_var.push_str(&var_type);
	}
	else
	{
		if no_add == false
		{
			new_var.push_str(&the_name);
		}

	}

	if make_equal == true
	{
		new_var.push_str(" = ");
		if is_in(&the_value,"(-spc)")
		{
			new_var.push_str(&replace_all(&the_value,"(-spc)"," "));
		}
		else
		{
			new_var.push_str(&the_value);
		}
	}
	new_var.push_str(&variable_content);

	unsafe
	{
		//layer 2 debugging
		if DEBUG_2
		{
			println!("{}[return]:>>>",tag_name);
			println!("{}\t{{",tag_name);
			println!("{}",new_var.to_string());
			println!("{}\t}}",tag_name);
		}
	}


	return new_var.to_string();
}

fn gen_code(the_tabs: &str, get_me: &str) -> String
{
	let mut the_code = String::new();
	let mut the_args: [String; 2] = ["".to_string(),"".to_string()];

	if is_in(&get_me," ")
	{
		the_args[0] = before_split(&get_me," ");
		the_args[1] = after_split(&get_me," ");
	}
	else
	{
		the_args[0] = get_me.to_string();
		the_args[1] = "".to_string();
	}

	if starts_with(&the_args[0], "class:")
	{
		the_code.push_str(&gen_class(&the_args[0],&the_args[1]));
	}
	else if starts_with(&the_args[0], "struct:")
	{
		the_code.push_str(&gen_struct(&the_args[0],&the_args[1]));
	}
	else if starts_with(&the_args[0], "method:")
	{
		the_code.push_str(&gen_method(&the_tabs,&the_args[0],&the_args[1]));
	}
	else if starts_with(&the_args[0], "loop:")
	{
		the_code.push_str(&gen_loop(&the_tabs, &the_args[0], &the_args[1]));
	}
	else if starts_with(&the_args[0], "logic:")
	{
		the_code.push_str(&gen_logic(&the_tabs, &the_args[0], &the_args[1]));
	}
	else if starts_with(&the_args[0], "var:")
	{
		the_code.push_str(&gen_variables(&the_tabs, &the_args[0], &the_args[1]));
	}
	else if starts_with(&the_args[0], "stmt:")
	{
		the_code.push_str(&gen_statements(&the_tabs, &the_args[0], &the_args[1]));
	}
/*
	else if starts_with(&the_args[0], "condition")
	{
		the_code.push_str(&gen_conditions(&the_args[0]));
	}
	else if starts_with(&the_args[0], "params")
	{
		the_code.push_str(&gen_parameters(&the_tabs, &the_args[0]));
	}
*/
	return the_code;
}

fn example(tag: &str)
{
	let mut quoted_message = String::from("");
	let mut item: String;
	let mut quote_total: i32 = 0;

	let mut user_in = String::new();
//	let mut new_user_in = String::from("");
	if is_in(tag, " ")
	{
		let all: Vec<&str> = tag.split(" ").collect();
		for new_item in &all
		{
			item = new_item.to_string();
			quote_total += quote_count(&item);
			//This all to handle quotes...consider writing this into a function instead of having this all messed around...still works though
			//{
			if quote_total != 0
			{
				if is_even_number(quote_total)
				{
					quote_total = 0;
					if quoted_message.to_string() == ""
					{
						if is_in(&item," ")
						{
							item = replace_all(&item, " ","(-spc)")
						}
						quoted_message.push_str(&translate_tag(&item));
					}
					else
					{
						quoted_message.push_str("(-spc)");
						quoted_message.push_str(&translate_tag(&item));
					}

					item = quoted_message.to_string();
					if user_in.to_string() == ""
					{
						user_in = translate_tag(&item);
					}
					else
					{
						user_in.push_str(" ");
						user_in.push_str(&translate_tag(&item));
					}
					quoted_message = String::from("");
				}
				else
				{
					if quoted_message.to_string() == ""
					{
						if is_in(&item," ")
						{
							item = replace_all(&item, " ","(-spc)")
						}
						quoted_message.push_str(&item);
					}
					else
					{
						quoted_message.push_str("(-spc)");
						quoted_message.push_str(&translate_tag(&item));
					}
				}
			//}
			}
			else
			{
				if user_in == ""
				{
					user_in.push_str(&translate_tag(&item));
				}
				else
				{
					user_in.push_str(" ");
					user_in.push_str(&translate_tag(&item));
				}
			}
/*
			if user_in == ""
			{
				user_in.push_str(&translate_tag(&item));
			}
			else
			{
				user_in.push_str(&translate_tag(" "));
				user_in.push_str(&translate_tag(&item));
			}
*/
		}
	}
	println!("Command: {}",&tag);
	println!("");
	println!("\t{{OUTPUT}}");
	println!("{}",char_translate_to(&gen_code("", &user_in)));
//	println!("{}",gen_code("", &user_in));
}

fn main()
{
	let mut quoted_message = String::from("");
	let mut item: String;
	let mut quote_total: i32 = 0;

	let mut has_run_banner: bool = false;
	let mut arg_count: i32 = 0;
	let mut user_in = String::new();
	let mut finished_content: String;
//	let version = &the_version();

	loop
	{
		//CLI arguments
		for args in env::args().skip(1)
		{
			item = args.to_string();
			if item == "-v"
			{
				unsafe
				{
					DEBUG_1 = true;
				}
			}
			else if item == "-vv"
			{
				unsafe
				{
					DEBUG_1 = true;
					DEBUG_2 = true;
				}
			}
			else if item == "-vvv"
			{
				unsafe
				{
					DEBUG_1 = true;
					DEBUG_2 = true;
					DEBUG_3 = true;
				}
			}
			else
			{
				quote_total += quote_count(&item);
				//This all to handle quotes...consider writing this into a function instead of having this all messed around...still works though
				//{
				if quote_total != 0
				{
					if is_even_number(quote_total)
					{
						quote_total = 0;
						if quoted_message.to_string() == ""
						{
							if is_in(&item," ")
							{
								item = replace_all(&item, " ","(-spc)")
							}
							quoted_message.push_str(&translate_tag(&item));
						}
						else
						{
							quoted_message.push_str("(-spc)");
							quoted_message.push_str(&translate_tag(&item));
						}

						item = quoted_message.to_string();

						if user_in.to_string() == ""
						{
							user_in = translate_tag(&item);
						}
						else
						{
							user_in.push_str(" ");
							user_in.push_str(&translate_tag(&item));
						}
						quoted_message = String::from("");
					}
					else
					{
						if quoted_message.to_string() == ""
						{
							if is_in(&item," ")
							{
								item = replace_all(&item, " ","(-spc)")
							}
							quoted_message.push_str(&item);
						}
						else
						{
							quoted_message.push_str("(-spc)");
							quoted_message.push_str(&translate_tag(&item));
						}
					}
				//}
				}
				else
				{
					if user_in == ""
					{
						user_in.push_str(&translate_tag(&item));
					}
					else
					{
						user_in.push_str(" ");
						user_in.push_str(&translate_tag(&item));
					}
				}

				arg_count += 1;
			}
		}

		if arg_count == 0
		{
			if has_run_banner == false
			{
				banner();
				has_run_banner = true;
			}

			user_in = raw_input("<<shell>> ");

			if is_in(&user_in," ")
			{
				let input_by_user = user_in.to_owned();
				user_in = String::from("");

				let all_args: Vec<&str> = input_by_user.split(" ").collect();
				for for_item in &all_args
				{
					item = for_item.to_string();
					if item == "-v"
					{
						unsafe
						{
							DEBUG_1 = true;
						}
					}
					else if item == "-vv"
					{
						unsafe
						{
							DEBUG_1 = true;
							DEBUG_2 = true;
						}
					}
					else if item == "-vvv"
					{
						unsafe
						{
							DEBUG_1 = true;
							DEBUG_2 = true;
							DEBUG_3 = true;
						}
					}
					else
					{
						quote_total += quote_count(&item);
						//This all to handle quotes...consider writing this into a function instead of having this all messed around...still works though
						//{
						if quote_total != 0
						{
							if is_even_number(quote_total)
							{
								quote_total = 0;
								if quoted_message.to_string() == ""
								{
									if is_in(&item," ")
									{
										item = replace_all(&item, " ","(-spc)")
									}
									quoted_message.push_str(&translate_tag(&item));
								}
								else
								{
									quoted_message.push_str("(-spc)");
									quoted_message.push_str(&translate_tag(&item));
								}

								item = quoted_message.to_string();

								if user_in.to_string() == ""
								{
									user_in = translate_tag(&item);
								}
								else
								{
									user_in.push_str(" ");
									user_in.push_str(&translate_tag(&item));
								}
								quoted_message = String::from("");
							}
							else
							{
								if quoted_message.to_string() == ""
								{
									if is_in(&item," ")
									{
										item = replace_all(&item, " ","(-spc)")
									}
									quoted_message.push_str(&item);
								}
								else
								{
									quoted_message.push_str("(-spc)");
									quoted_message.push_str(&translate_tag(&item));
								}
							}
						//}
						}
						else
						{
							if user_in == ""
							{
								user_in.push_str(&translate_tag(&item));
							}
							else
							{
								user_in.push_str(" ");
								user_in.push_str(&translate_tag(&item));
							}
						}
					}
				}
			}

			if user_in == "exit"
			{
				break;
			}
/*
			else if (user_in == "clear")
			{
				clear();
			}
*/
			else if user_in == "version"
			{
				println!("{}",SHELL_VERSION);
			}
			else if starts_with(&user_in, "help")
			{
				the_help(&user_in);
			}
		}

		if starts_with(&user_in, "help")
		{
			the_help(&user_in);
		}
		else if user_in == "--version"
		{
			println!("{}",SHELL_VERSION);
		}
		else
		{
			finished_content = gen_code("",&user_in);
			if finished_content != ""
			{
				finished_content = char_translate_to(&finished_content);
				println!("{}",finished_content);
			}
		}
		if arg_count > 0
		{
			break;
		}
	}
}
