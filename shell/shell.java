import java.util.Scanner;
import java.io.InputStreamReader;
import java.io.InputStream;
import java.io.BufferedInputStream;
import java.io.BufferedReader;
import java.io.IOException;

/**
 *
 * @author joespider
 */

//class name
public class shell {
	private static String Version = "0.1.45";

	//layer 1 debugging
	private static boolean Debug1 = false;

	//layer 2 debugging
	private static boolean Debug2 = false;

	//layer 3 debugging
	private static boolean Debug3 = false;

	private static String TheKind = "";
	private static String TheName = "";
	private static String TheKindType = "";
	private static String TheDataType = "";
	private static String TheCondition = "";
	private static String Parameters = "";

	private static void Help(String Type)
	{
		Type = AfterSplit(Type,":");
		if (Type.equals("class"))
		{
			print("{Purpose}");
			print("This is the generate a class for Java using nested elements");
			print("");
			print("{Elements}");
			print("{class}<name>:<param>\twhere \"<name>\" is the name of your class and <params> are the parameters for the class constructor");
			print("[]-<elements>\t\twhere, this called right after the class called, populates the class constructor");
			print("{c}-[]<name>:<params>\twhere \"<name>\" is the name of the class, for additional constructors");
			print("{c}-<element>\t\twhere \"<element>\" are to be called from class");
			print("");
			print("{Usage}");
			print("{class}<name> {c}-<element>");
			print("{class}<name>:<params> []-<constructor> {c}-<element>");
			print("");

			print("{EXAMPLE}");
			Example("{class}clock []-equals(hr):0 []-equals(min):0 []-equals(date):\"00/00/0000\" []-[print]:\"ClockStarted\" []-el {c}-[]clock:(int)one,(int)two,(String)three []-equals(hr):one []-equals(min):two []-equals(date):three []-[print]:\"ClockStarted\" []-el {c}-var(protected):(bool)reset {c}-var(private):(int)hr {c}-var(private):(int)min {c}-var(private):(String)date {c}-nl {c}-[]Hr:(int)number []-equals((int)value):number []-if:number<25 +-equals(hr):Value {c}-nl {c}-[int-value]Hr: []-(int)value:()hr []-el {c}-nl {c}-[]Min:(int)number []-equals((int)value):number []-if:number<61 +-equals(min):Value {c}-nl {c}-[int-value]Min: []-equals((int)value):min {c}-nl {c}-[]Date:(String)TheDate []-equals((String)value):TheDate []-if:TheDate!=\"0/0/0000\" +-equals(date):Value {c}-nl {c}-[String-value]Date: []-equals((String)value):date {c}-nl");
		}
		else if (Type.equals("struct"))
		{
//			print("(<type>)<name>");
//			print("");
			print("Struct is not made just yet");
		}
		else if (Type.equals("method"))
		{
			print("[<data>]<name>:<parameters>");
			print("[<data>-<return>]<name>:<parameters>");
			print("");
			Example("[String-Type]FoodAndDrink:(String)Food []-if:Food!=\"\" +->if:[IsDrink]:drink==true +-(Type):\"Drink\" +-el +->>if:[IsNotEmpty]:Food +-[Drink]:Food +-el +->>>if:mood!=\"happy\" +-[print]:\"I am \"+mood +-el +->>>>if:mood==\"unhappy\" +-[ChearUp]:mood +-el +-[print]:\"I am \"+mood +-el <<<<-+-[ImHappy]: <<<<-+-el <<<-+-[Refill]: <<<-+-el <<-+-[Complete]: <<-+-el <<-+-[NewLine]: <<-+-el +->else-if:[IsFood]:Food==true +-(Type):\"Food\" +-el +->>while:[IsNotEmpty]:Food o-[Eat]:Food o-el o->>if:mood!=\"happy\" +-[print]:\"I am \"+mood +-el +->>>do-while:mood==\"unhappy\" o-[ChearUp]:mood o-el o-[print]:\"I am \"+mood o-el <<<<-+-[print]:\"I am \"+mood+\" now\" <<<<-+-el +->else +-(Type):\"Not Food or Drink\" +-el []-else +-(Type):\"Not Food or Drink\" +-el []-nl []-[print]:\"It works!!!\" []-el");
			Example("[]clock []-(int)time:[start]: []-el []-nl []-if:here +-[stop]: +-el []-nl []-[begin]: []-el []-nl []-if: +-[end]: +-el []-else +-[reset]: +-el []-for: o-[count]: o-el");
		}
		else if (Type.equals("loop"))
		{
			print("<loop>:<condition>");
			print("");
			print("{loop}");
			print("for:");
			print("do-while:");
			print("while:");
			print("");
			print("{EXAMPLE}");
			print("");
			Example("while:Type(-spc)==(-spc)\"String\"");
			Example("do-while:Type==\"String\" o-[work]: o-el");
			Example("while:true >if:[IsString]:drink==true [drink]: el >>if:drink==\"coke\" >>else nl >else-if:[IsInt]:drink==false nl >else >>if: nl >>else nl");
			Example("while:true >if:[IsString]:drink==true >>if:drink==\"coke\" >>else nl >else-if:[IsInt]:drink==false nl >else >>if: >>nl >>else nl");
			Example("while:Food!=\"\" o->if:[IsDrink]:drink==true +-(Type):\"Drink\" +-el +->>while:[IsNotEmpty]:Food o-[Drink]:Food o-el o->>>if:mood!=\"happy\" +-[print]:\"I am \"+mood +-el +->>>>do-while:mood==\"unhappy\" o-[ChearUp]:mood o-el o-[print]:\"I am \"+mood o-el <<<<-+-[print]:\"I am \"+mood+\" now\" <<<<-+-el o->else-if:[IsDrink]:drink==true +-()Type=\"Drink\" +-el +->>while:[IsNotEmpty]:Food o-[Drink]:Food o-el o->>>if:mood!=\"happy\" +-[print]:\"I am \"+mood +-el +->>>>do-while:mood==\"unhappy\" o-[ChearUp]:mood o-el o-[print]:\"I am \"+mood o-el <<<<-+-[print]:\"I am \"+mood+\" now\" <<<<-+-el o->else +-(Type):\"Not Food or Drink\" +-el");
		}
		else if (Type.equals("logic"))
		{
			print("<logic>:<condition>");
			print("");
			print("{logic}");
			print("if:");
			print("else-if:");
			print("else");
			print("");
			print("{EXAMPLE}");
			print("");
			Example("if:Type==\"String\"");
			Example("else-if:Type==\"String\"");
			Example("else");
			Example("if:true (String)drink:[Pop]:one,two el >if:[IsString]:drink==true [drink]: el >>if:drink==\"coke\" >>else nl >else-if:[IsInt]:drink==false nl >else >>if: nl >>else nl");
			Example("if:true (String)drink:[Pop]:one,two el >if:[IsString]:drink==true >>if:drink==\"coke\" >>else nl >else-if:[IsInt]:drink==false nl >else >>if: nl >>else nl");
			Example("if:Food!=\"\" +->if:[IsDrink]:drink==true +-(Type):\"Drink\" +-el +->>if:[IsNotEmpty]:Food +-[Drink]:Food +-el +->>>if:mood!=\"happy\" +-[print]:\"I am \"+mood +-el +->>>>if:mood==\"unhappy\" +-[ChearUp]:mood +-el +-[print]:\"I am \"+mood +-el <<<<-+-[ImHappy]: <<<<-+-el <<<-+-[Refill]: <<<-+-el <<-+-[Complete]: <<-+-el <<-+-[NewLine]: <<-+-el +->else-if:[IsFood]:Food==true +-(Type):\"Food\" +-el +->>while:[IsNotEmpty]:Food o-[Eat]:Food o-el o->>if:mood!=\"happy\" +-[print]:\"I am \"+mood +-el +->>>do-while:mood==\"unhappy\" o-[ChearUp]:mood o-el o-[print]:\"I am \"+mood o-el <<<<-+-[print]:\"I am \"+mood+\" now\" <<<<-+-el +->else +-(Type):\"Not Food or Drink\" +-el");
			Example("switch:code case:1 +-(answer):\"Nope\" +-el default: +-(answer):\"nope\" +-el");
		}
		else if (Type.equals("var"))
		{
			Example("(Type):\"Not Food or Drink\" el");
			Example("(std::string)name:\"\" el (int)point:0 el (std::string)james=\"James\" el (int)help el (help):0 el");
			Example("(auto)drink:[Pop]:\"\" el");
			Example("(v:string)messages:\"This is it\",\"and another one\" el");
		}
		else if (Type.equals("stmt"))
		{
			print(Type+":<type>");
			print(Type+":method\t\tcall a method");
			print(Type+":endline\t\tPlace the \";\" at the end of the statement");
			print(Type+":newline\t\tPlace and empty line");
			print(Type+":method-<name>\tcall a method and the name of the method");
			Example("(v:messages):\"here is another\" el");
			Example("(v:messages[0]):\"here is another\" el");
		}
		else
		{
			print("Components to Generate");
			print("class\t\t:\t\"Create a class\"");
//			print("struct\t\t:\t\"Create a struct\"");
			print("method\t\t:\t\"Create a method\"");
			print("loop\t\t:\t\"Create a loop\"");
			print("logic\t\t:\t\"Create a logic\"");
			print("var\t\t:\t\"Create a variable\"");
			print("stmt\t\t:\t\"Create a statment\"");
			print(">\t\t:\t\"next loop/logic element is nested in previous loop/logic\"");
			print("[]-<type>\t:\t\"assigne the next element to method content only\"");
			print("+-<type>\t:\t\"assigne the next element to logic content only\"");
			print("o-<type>\t:\t\"assigne the next element to loop content only\"");
			print("<-<type>\t:\t\"assigne the next element to previous element\"");
			print("<<-<type>\t:\t\"assigne the next element to 2 previous element\"");
			print("");
			print("help:<type>");
		}
	}

	//Get User input
	private static String raw_input(String Message)
	{
		String input = "";
		//User input from terminal
		Scanner UserIn = new Scanner(System.in);
		System.out.print(Message);
		input = UserIn.nextLine();
		return input;
	}

	//Print Output
	private static void print(Object out)
	{
		System.out.println(out);
	}

	private static String BeforeSplit(String Str, String splitAt)
	{
		if (Str.contains(splitAt))
		{
			String[] newString;
			int length = 0;
			if (splitAt.equals(")"))
			{
				newString = split(Str, "\\)");
				length = len(newString);
			}
			else if (splitAt.equals("("))
			{
				newString = split(Str, "\\(");
				length = len(newString);
			}
			else if (splitAt.equals("]"))
			{
				newString = split(Str, "\\]");
				length = len(newString);
			}
			else if (splitAt.equals("["))
			{
				newString = split(Str, "\\[");
				length = len(newString);
			}
			else
			{
				newString = split(Str, splitAt);
				length = len(newString);
			}

			if (length != 0)
			{
				return newString[0];
			}
			else
			{
				return "";
			}

		}
		else
		{
			return "";
		}
	}

	private static String AfterSplit(String Str, String splitAt)
	{
		if (Str.contains(splitAt))
		{
			StringBuilder SplitContent = new StringBuilder("");
			String[] newString;

			if (splitAt.equals(")"))
			{
				newString = split(Str, "\\)");
			}
			else if (splitAt.equals("("))
			{
				newString = split(Str, "\\(");
			}
			else if (splitAt.equals("]"))
			{
				newString = split(Str, "\\]");
			}
			else if (splitAt.equals("["))
			{
				newString = split(Str, "\\[");
			}
			else if (splitAt.equals("{"))
			{
				newString = split(Str, "\\{");
			}
			else if (splitAt.equals("}"))
			{
				newString = split(Str, "\\}");
			}
			else
			{
				newString = split(Str, splitAt);
			}

			for (int lp = 1; lp < len(newString); lp++)
			{
				if (lp > 1)
				{
					SplitContent.append(splitAt);
				}
				SplitContent.append(newString[lp]);

				if (((lp+1) == len(newString)) && (EndsWith(Str,splitAt)))
				{
					SplitContent.append(splitAt);
				}
			}

			return SplitContent.toString();
		}
		else
		{
			return "";
		}
	}

	private static String[] split(String message, String by)
	{
		String[] vArray = message.split(by);
		return vArray;
	}

	private static String[] split(String message, String by, int plc)
	{
		String[] vArray = message.split(by,plc);
		return vArray;
	}

	private static String replaceAll(String message, String sBy, String jBy)
	{
		String[] SplitMessage = split(message,sBy);
		String NewMessage = join(SplitMessage,jBy);
		return NewMessage;
	}

	private static String join(String[] Str, String ToJoin)
	{
		String message = String.join(ToJoin, Str);
		return message;
	}
	private static boolean IsIn(String Str, String Sub)
	{
		boolean found = false;
		if (Str.contains(Sub))
		{
			found = true;
		}
		return found;
	}

	//Check if string begins with substring
	private static boolean StartsWith(String Str, String Start)
	{
		boolean ItDoes = Str.startsWith(Start);
		return ItDoes;
	}

	//Check if string ends with substring
	private static boolean EndsWith(String Str, String Start)
	{
		boolean ItDoes = Str.endsWith(Start);
		return ItDoes;
	}

	//get array length
	private static int len(String[] array)
	{
		int length = array.length;
		return length;
	}

	//get string length
	private static int len(String word)
	{
		int length = word.length();
		return length;
	}

	//Append content to array
	private static String[] Append(String[] ArrayName, String content)
	{
		int i = ArrayName.length;
		//growing temp array
		String[] temp = new String[i];
		//copying ArrayName array into temp array.
		System.arraycopy(ArrayName, 0, temp, 0, i);
		//creating a new array
		ArrayName = new String[i+1];
		//copying temp array into ArrayName
		System.arraycopy(temp, 0, ArrayName, 0, i);
		//storing user input in the arrayn
		ArrayName[i] = content;
		return ArrayName;
	}

	private static boolean IsEvenNumber(int number)
	{
		if ( number % 2 == 0 )
		{
			return true;
		}
		else
		{
			return false;
		}
	}

	private static int QuoteCount(String Input)
	{
		char checkCharacter = '"';
		int count = 0;

		for (char c : Input.toCharArray())
		{
			if (c == checkCharacter)
			{
				count++;
			}
		}
		return count;
	}

	private static String Shell(String[] command)
	{
		String ShellOut = "";
		Runtime r = Runtime.getRuntime();
		try
		{
			Process p = r.exec(command);
			InputStream in = p.getInputStream();
			BufferedInputStream buf = new BufferedInputStream(in);
			InputStreamReader inread = new InputStreamReader(buf);
			BufferedReader bufferedreader = new BufferedReader(inread);
			// Read the ls output
			String line;
			while ((line = bufferedreader.readLine()) != null)
			{
				if (ShellOut.equals(""))
				{
					// Print the content on the console
					ShellOut = line;
				}
				else
				{
					ShellOut = ShellOut+"\n"+line;
				}
			}
			// Check for ls failure
			try
			{
				if (p.waitFor() != 0)
				{
					System.err.println("exit value = " + p.exitValue());
				}
			}
			catch (InterruptedException e)
			{
				System.err.println(e);
			}
			finally
			{
				// Close the InputStream
				bufferedreader.close();
				inread.close();
				buf.close();
				in.close();
			}
		}
		catch (IOException e)
		{
			System.err.println(e.getMessage());
		}
		return ShellOut;
	}



/*
	----[shell]----
*/

	private static String ReplaceTag(String Content, String Tag, boolean All)
	{
		if ((IsIn(Content," ")) && (StartsWith(Content, Tag)))
		{

			boolean remove = true;
			StringBuilder NewContent = new StringBuilder("");
			String Next = "";
			String[] all_items = split(Content," ");
			int end = len(all_items);
			int lp = 0;
			while (lp != end)
			{
				Next = all_items[lp];
				//element starts with tag
				if (StartsWith(Next, Tag) && (remove == true))
				{
					//remove tag
					Next = AfterSplit(Next,"-");
					if (All)
					{
						remove = false;
					}
				}

				if (NewContent.toString().equals(""))
				{
					NewContent.append(Next);
				}
				else
				{
					NewContent.append(" ");
					NewContent.append(Next);
				}
				lp++;
			}
			Content = NewContent.toString();
		}
		//Parse Content as long as there is a Tag found at the beginning
		else if ((!IsIn(Content," ")) && (StartsWith(Content, Tag)))
		{
			//removing tag
			Content = AfterSplit(Content,"-");
		}
		return Content;
	}

	private static String getCpl()
	{
		String[] Command = {"javac", "--version"};
		return Shell(Command);
	}

	private static void banner()
	{
		String cplV = getCpl();
		String theOS = System.getProperty("os.name");
		print(cplV);
		print("[Java "+Version+"] on "+ theOS);
		print("Type \"help\" for more information.");
	}

	//https://www.geeksforgeeks.org/java/java-util-vector-class-java/
	private static String VectAndArray(String Name, String TheDataType, String VectorOrArray, String Action, String TheValue)
	{
		StringBuilder TheReturn = new StringBuilder("");
		if (VectorOrArray.equals("vector"))
		{
			if (Action.equals("variable"))
			{
				if (!TheValue.equals(""))
				{
					if ((StartsWith(TheValue,"[")) && (IsIn(TheValue,"]")))
					{
						TheValue = TranslateTag(TheValue);
						TheValue = GenCode("",TheValue);
						TheReturn.append("Vector<");
						TheReturn.append(TheDataType);
						TheReturn.append("> ");
						TheReturn.append(Name);
						TheReturn.append(" = new Vector<>(");
						TheReturn.append(TheValue);
						TheReturn.append(")");
					}
					else
					{
						TheReturn.append("Vector<");
						TheReturn.append(TheDataType);
						TheReturn.append("> ");
						TheReturn.append(Name);
						TheReturn.append(" = new Vector<>(");
						TheReturn.append(TheValue);
						TheReturn.append(")");
					}
				}
				else
				{
					TheReturn.append("Vector<");
					TheReturn.append(TheDataType);
					TheReturn.append("> ");
					TheReturn.append(Name);
					TheReturn.append(" = new Vector<>()");
				}
			}
			else
			{
				if ((!IsIn(Name,"[")) && (!IsIn(Name,"]")))
				{
					TheValue = TranslateTag(TheValue);
					TheValue = GenCode("",TheValue);

					TheReturn.append(Name);
					TheReturn.append(".add(");
					TheReturn.append(TheValue);
					TheReturn.append(")");
				}
				else
				{
					if (!TheValue.equals(""))
					{
						TheValue = TranslateTag(TheValue);
						TheValue = GenCode("",TheValue);

						TheReturn.append(Name);
						TheReturn.append(" = ");
						TheReturn.append(TheValue);
					}
					else
					{
						TheReturn.append(Name);
					}
				}
			}
		}
		else if (VectorOrArray.equals("array"))
		{
			String plc = "";

			if (Action.equals("variable"))
			{
				if (IsIn(TheDataType,"[") && EndsWith(TheDataType,"]"))
				{
					plc = AfterSplit(TheDataType,"[");
					plc = BeforeSplit(plc,"]");
					TheDataType = BeforeSplit(TheDataType,"[");
				}
				TheDataType = DataType(TheDataType,false);
				if (!TheValue.equals(""))
				{

					if ((StartsWith(TheValue,"[")) && (IsIn(TheValue,"]")))
					{
						TheValue = TranslateTag(TheValue);
						TheValue = GenCode("",TheValue);

						TheReturn.append(TheDataType);
						TheReturn.append(" ");
						TheReturn.append(Name);
						TheReturn.append("[");
						TheReturn.append(plc);
						TheReturn.append("] = ");
						TheReturn.append(TheValue);
					}
					else
					{
						TheValue = TranslateTag(TheValue);
						TheValue = GenCode("",TheValue);

						TheReturn.append(TheDataType);
						TheReturn.append(" ");
						TheReturn.append(Name);
						TheReturn.append("[");
						TheReturn.append(plc);
						TheReturn.append("] = {");
						TheReturn.append(TheValue);
						TheReturn.append("}");
					}
				}
				else
				{
					TheReturn.append(TheDataType);
					TheReturn.append(" ");
					TheReturn.append(Name);
					TheReturn.append("[");
					TheReturn.append(plc);
					TheReturn.append("]");
				}
			}
			else
			{
				if (IsIn(Name,"[") && EndsWith(Name,"]"))
				{
					plc = AfterSplit(Name,"[");
					plc = BeforeSplit(plc,"]");
					Name = BeforeSplit(Name,"[");
				}

				if (!TheValue.equals(""))
				{
					TheValue = TranslateTag(TheValue);
					TheValue = GenCode("",TheValue);

					TheReturn.append(Name);
					TheReturn.append("[");
					TheReturn.append(plc);
					TheReturn.append("] = ");
					TheReturn.append(TheValue);
				}
				else
				{
					TheReturn.append(Name);
					TheReturn.append("[");
					TheReturn.append(plc);
					TheReturn.append("]");
				}
			}
		}

		return TheReturn.toString();
	}

	public static String AlgoTags(String Algo)
	{
		boolean IsCallMethod = false;
		StringBuilder NewTags = new StringBuilder("");
		String Action = "";
		String Args = "";
		String DataType = "";
		String ReturnKey = "";
		String ReturnValue = "";

		if (IsIn(Algo,":"))
		{
			Action = BeforeSplit(Algo,":");
			Args = AfterSplit(Algo,":");
		}

		if ((StartsWith(Algo,"concat(")) && (IsIn(Algo,"):")) && (!Args.equals("")))
		{
			ReturnKey = AfterSplit(Action,"(");
			ReturnKey = BeforeSplit(ReturnKey,")");

			if (IsIn(Args,","))
			{
				ReturnValue = "()"+ReturnKey;
				String[] AllArgs = split(Args,",");
				StringBuilder NewArgs = new StringBuilder();
				int lp = 0;
				int end = len(AllArgs);
				while (lp != end)
				{
					if (lp == 0)
					{
						NewArgs.append(AllArgs[lp]);
					}
					else
					{
						NewArgs.append(" ()");
						NewArgs.append(AllArgs[lp]);
					}
					lp++;
				}
				ReturnValue = NewArgs.toString();
				NewTags.append("()");
				NewTags.append(ReturnKey);
				NewTags.append(":()");
				NewTags.append(ReturnValue);
			}
		}
		else if ((StartsWith(Algo,"incre(")) && (IsIn(Algo,"):")) && (Args.equals("")))
		{
			ReturnKey = AfterSplit(Action,"(");
			ReturnKey = BeforeSplit(ReturnKey,")");
			ReturnValue = " ()+ ()+";
			NewTags.append("()");
			NewTags.append(ReturnKey);
			NewTags.append(ReturnValue);
		}
		else if ((StartsWith(Algo,"incre(")) && (IsIn(Algo,"):")) && (!Args.equals("")))
		{

			ReturnKey = AfterSplit(Action,"(");
			ReturnKey = BeforeSplit(ReturnKey,")");
			ReturnValue = " ()+ ()= ()"+Args;
			NewTags.append("()");
			NewTags.append(ReturnKey);
			NewTags.append(ReturnValue);
		}
		else if ((StartsWith(Algo,"decre(")) && (IsIn(Algo,"):")) && (Args.equals("")))
		{
			ReturnKey = AfterSplit(Action,"(");
			ReturnKey = BeforeSplit(ReturnKey,")");
			ReturnValue = " ()- ()-";
			NewTags.append("()");
			NewTags.append(ReturnKey);
			NewTags.append(ReturnValue);
		}
		else if ((StartsWith(Algo,"decre(")) && (IsIn(Algo,"):")) && (!Args.equals("")))
		{

			ReturnKey = AfterSplit(Action,"(");
			ReturnKey = BeforeSplit(ReturnKey,")");
			ReturnValue = " ()- ()= ()"+Args;
			NewTags.append("()");
			NewTags.append(ReturnKey);
			NewTags.append(ReturnValue);
		}
		else if ((StartsWith(Algo,"equals(")) && (IsIn(Algo,"):")) && (!Args.equals("")))
		{
			if (StartsWith(Args,"["))
			{
				IsCallMethod = true;
			}

			ReturnValue = Args;

			if (StartsWith(Action,"equals(("))
			{
				ReturnKey = AfterSplit(Action,"(");
				ReturnKey = AfterSplit(ReturnKey,"(");
				DataType = BeforeSplit(ReturnKey,")");
				ReturnKey = AfterSplit(ReturnKey,")");
				ReturnKey = BeforeSplit(ReturnKey,")");
				if (IsCallMethod == true)
				{
					NewTags.append("(");
					NewTags.append(DataType);
					NewTags.append(")");
					NewTags.append(ReturnKey);
					NewTags.append(":");
					NewTags.append(ReturnValue);
				}
				else
				{
					NewTags.append("(");
					NewTags.append(DataType);
					NewTags.append(")");
					NewTags.append(ReturnKey);
					NewTags.append(":");
					NewTags.append(ReturnValue);
				}
			}
			else
			{
				ReturnKey = AfterSplit(Action,"(");
				ReturnKey = BeforeSplit(ReturnKey,")");
				if (IsCallMethod == true)
				{
					NewTags.append("()");
					NewTags.append(ReturnKey);
					NewTags.append(":");
					NewTags.append(ReturnValue);
				}
				else
				{
					NewTags.append("()");
					NewTags.append(ReturnKey);
					NewTags.append(":");
					NewTags.append(ReturnValue);
				}
			}
		}
		else if ((Algo.equals("concat():")) || (Algo.equals("decre():")) || (Algo.equals("incre():")) || (Algo.equals("equals():")))
		{
			NewTags.append("");
		}
		else if (Algo.equals("main():"))
		{
			NewTags.append("[]main:cli");
		}
		else if (Algo.equals("main(cli):"))
		{
			NewTags.append("[cli]main:cli");
		}
		else
		{
			NewTags.append(Algo);
		}

		return NewTags.toString();
	}

	public static String CharTranslateFrom(String Message)
	{
		if (IsIn(Message,"==\""))
		{
			int quoteCount = 0;
			boolean IsEven = true;

			String[] SplitMessage = split(Message,"==\"");
			for (int lp = 0;lp != len(SplitMessage);lp++)
			{
				quoteCount = QuoteCount(SplitMessage[lp]);
				IsEven = IsEvenNumber(quoteCount);
				if ((IsEven == false) && (quoteCount > 0))
				{
					String[] newStr = {"",""};
					newStr[0] = SplitMessage[lp].substring(0,SplitMessage[lp].lastIndexOf('"'))+"\")";
					newStr[1] = SplitMessage[lp].substring(SplitMessage[lp].lastIndexOf('"') + 1);
					SplitMessage[lp] = newStr[0]+newStr[1];
				}
			}
			Message = join(SplitMessage,"(-eq)\"");
		}
		else if (IsIn(Message,"=="))
		{
			Message = replaceAll(Message, "==","(-eq)");
		}

		if (IsIn(Message,"||"))
		{
			String[] SplitMessage = split(Message,"\\|\\|");
			for (int lp = 0;lp != len(SplitMessage);lp++)
			{
				SplitMessage[lp] = CharTranslateFrom(SplitMessage[lp]);
			}
			Message = join(SplitMessage,"(-or)");
		}

		if (IsIn(Message,"&&"))
		{
			String[] SplitMessage = split(Message,"&&");
			for (int lp = 0;lp != len(SplitMessage);lp++)
			{
				SplitMessage[lp] = CharTranslateFrom(SplitMessage[lp]);
			}
			Message = join(SplitMessage,"(-and)");
		}

		if (IsIn(Message,"<="))
		{
			Message = replaceAll(Message, "<=","(-le)");
		}

		if (IsIn(Message,"<"))
		{
			Message = replaceAll(Message, "<","(-lt)");
		}

		if (IsIn(Message,"!=\""))
		{
			int quoteCount = 0;
			boolean IsEven = true;

			String[] SplitMessage = split(Message,"!=\"");
			SplitMessage[0] = "!"+SplitMessage[0];
			for (int lp = 0;lp != len(SplitMessage);lp++)
			{
				quoteCount = QuoteCount(SplitMessage[lp]);
				IsEven = IsEvenNumber(quoteCount);
				if ((IsEven == false) && (quoteCount > 0))
				{
					String[] newStr = {"",""};
					newStr[0] = SplitMessage[lp].substring(0,SplitMessage[lp].lastIndexOf('"'))+"\")";
					newStr[1] = SplitMessage[lp].substring(SplitMessage[lp].lastIndexOf('"') + 1);
					SplitMessage[lp] = newStr[0]+newStr[1];
				}
			}
			String NewMessage = join(SplitMessage,"!=\"");
			Message = replaceAll(NewMessage, "!=\"","(-ne)\"");
		}
		else if (IsIn(Message,"!="))
		{
			Message = replaceAll(Message, "!=","(-ne)");
		}

		return Message;
	}

	public static String CharTranslateTo(String Message)
	{
		if (IsIn(Message,"(-eq)\""))
		{
			Message = replaceAll(Message, "\\(-eq\\)\"",".equals(\"");
		}
		else if (IsIn(Message,"(-eq)"))
		{
			Message = replaceAll(Message, "\\(-eq\\)"," == ");
		}

		if (IsIn(Message,"(-le)"))
		{
			Message = replaceAll(Message, "\\(-le\\)"," <= ");
		}

		if (IsIn(Message,"(-lt)"))
		{
			Message = replaceAll(Message, "\\(-lt\\)"," < ");
		}

		if (IsIn(Message,"(-ne)\""))
		{
			Message = replaceAll(Message, "\\(-ne\\)\"",".equals(\"");
		}
		else if (IsIn(Message,"(-ne)"))
		{
			Message = replaceAll(Message, "\\(-ne\\)"," != ");
		}
/*
		if (IsIn(Message,"(-spc)"))
		{
			Message = replaceAll(Message, "\\(-spc\\)"," ");
		}
*/
		if (IsIn(Message,"(-spc)"))
		{
			Message = replaceAll(Message, "\\(-spc\\)"," ");
		}

		return Message;
	}

	public static String TranslateTag(String Input)
	{
		String TagName = "translate";
		//layer 1 debugging
		if (Debug1)
		{
			print(TagName+"[Input]:> "+Input);
		}

		StringBuilder TheReturn = new StringBuilder("");
		String Action = Input;
		String Value = "";
		String VarName = "";
		String NewTag = "";
		String TheDataType = "";
		StringBuilder Nest = new StringBuilder("");
		String Parent = "";
		String ContentFor = "";
		String OldDataType = "";

		//content for parent loops/logic
		if (StartsWith(Action, "<-"))
		{
			Action = AfterSplit(Action,"-");
			Parent = "parent-";
		}
		//content for future parent loops/logic
		else if (StartsWith(Action, "<<"))
		{
			Action = AfterSplit(Action,"<");
			Parent = "parent-";
		}
		//content for logic
		else if (StartsWith(Action, "+-"))
		{
			Action = AfterSplit(Action,"-");
			ContentFor = "logic-";
		}
		//content for loops
		else if (StartsWith(Action, "o-"))
		{
			Action = AfterSplit(Action,"-");
			ContentFor = "loop-";
		}
		else if (StartsWith(Action, "[]-"))
		{
			Action = AfterSplit(Action,"-");
			ContentFor = "method-";
		}
		else if (StartsWith(Action, "{c}-"))
		{
			Action = AfterSplit(Action,"-");
			ContentFor = "class-";
		}

		//constructor for classes
		else if (StartsWith(Action, "{const}-"))
		{
			Action = AfterSplit(Action,"-");
	//		ContentFor = "point:";
		}
/*
		else if (StartsWith(Action, "{s}-"))
		{
			Action = AfterSplit(Action,"-");
			ContentFor = "struct-";
		}

		//content for enum
		else if (StartsWith(Action, "{e}-"))
		{
			Action = AfterSplit(Action,"-");
			ContentFor = "enum-";
		}
*/
		// ">" becomes "nest-"
		while (StartsWith(Action, ">"))
		{
			Action = AfterSplit(Action,">");
			Nest.append("nest-");
		}

		//layer 2 debugging
		if (Debug2)
		{
			print(TagName+"[Parent]:>> "+Parent);
			print(TagName+"[ContentFor]:>> "+ContentFor);
			print(TagName+"[Nest]:>> "+Nest);
			print(TagName+"[Action]:>> "+Action);
		}

		if (StartsWith(Action,"concat(") || StartsWith(Action,"incre(") || StartsWith(Action,"decre(") || StartsWith(Action,"equals(") || StartsWith(Action,"main("))
		{
			String Algo = AlgoTags(Action);
			String NewAlgoTag = "";

			if (IsIn(Algo," "))
			{
				String[] all = split(Algo," ");
				int end = len(all);
				int lp = 0;
				while (lp != end)
				{
					NewAlgoTag = all[lp];
					if (TheReturn.toString().equals(""))
					{
						TheReturn.append(Parent);
						TheReturn.append(ContentFor);
						TheReturn.append(Nest);
						TheReturn.append(TranslateTag(NewAlgoTag));
					}
					else
					{
						TheReturn.append(" ");
						TheReturn.append(Parent);
						TheReturn.append(ContentFor);
						TheReturn.append(Nest);
						TheReturn.append(TranslateTag(NewAlgoTag));
					}

					if (StartsWith(Action,"equals("))
					{
						TheReturn.append(" ");
						TheReturn.append(Parent);
						TheReturn.append(ContentFor);
						TheReturn.append(Nest);
						TheReturn.append(TranslateTag("el"));
					}
					lp++;
				}
			}
			else
			{
				TheReturn.append(Parent);
				TheReturn.append(ContentFor);
				TheReturn.append(Nest);
				TheReturn.append(TranslateTag(Algo));
				if (StartsWith(Action,"equals("))
				{
					TheReturn.append(" ");
					TheReturn.append(Parent);
					TheReturn.append(ContentFor);
					TheReturn.append(Nest);
					TheReturn.append(TranslateTag("el"));
				}
			}
		}
		else if ((StartsWith(Action, "if:")) || (StartsWith(Action, "else-if:")) || (StartsWith(Action, "switch:")))
		{
			Value = AfterSplit(Action,":");
			Action = BeforeSplit(Action,":");
			NewTag = "logic:"+Action;

			Value = CharTranslateFrom(Value);

			Value = "logic-condition:"+Value;

			TheReturn.append(Parent);
			TheReturn.append(ContentFor);
			TheReturn.append(Nest.toString());
			TheReturn.append(NewTag);
			TheReturn.append(" ");
			TheReturn.append(Value);
		}
		else if ((StartsWith(Action, "case:")) || (StartsWith(Action,"default:")))
		{
			Value = AfterSplit(Action,":");
			Action = BeforeSplit(Action,":");
			NewTag = "logic:"+Action;

			Value = CharTranslateFrom(Value);

			Value = "logic-condition:"+Value;
			Nest.append("nest-");

			TheReturn.append(Parent);
			TheReturn.append(ContentFor);
			TheReturn.append(Nest.toString());
			TheReturn.append(NewTag);
			TheReturn.append(" ");
			TheReturn.append(Value);
		}
		//convert else to the old tags
		else if (Action.equals("else"))
		{
			NewTag = "logic:"+Action;
			TheReturn.append(Parent);
			TheReturn.append(ContentFor);
			TheReturn.append(Nest.toString());
			TheReturn.append(NewTag);
		}
		//convert while, for, and do-while, to the old tags
		else if ((StartsWith(Action, "while:")) || (StartsWith(Action, "for:")) || (StartsWith(Action, "do-while:")))
		{
			Value = AfterSplit(Action,":");
			Action = BeforeSplit(Action,":");
			NewTag = "loop:"+Action;

			Value = CharTranslateFrom(Value);

			Value = "loop-condition:"+Value;

			TheReturn.append(Parent);
			TheReturn.append(ContentFor);
			TheReturn.append(Nest.toString());
			TheReturn.append(NewTag);
			TheReturn.append(" ");
			TheReturn.append(Value);
		}
		//convert try and finally to the old tags
		else if ((Action.equals("try")) || (Action.equals("finally")) || (Action.equals("throw")))
		{
			NewTag = "errors:"+Action;
			TheReturn.append(Parent);
			TheReturn.append(ContentFor);
			TheReturn.append(Nest.toString());
			TheReturn.append(NewTag);
		}
		//convert try and finally to the old tags
		else if ((Action.equals("throw")) || (Action.equals("raise")))
		{
			NewTag = "errors:throw";
			TheReturn.append(Parent);
			TheReturn.append(ContentFor);
			TheReturn.append(Nest.toString());
			TheReturn.append(NewTag);
		}
		//convert catch to the old tags
		else if ((StartsWith(Action, "catch:")) || (StartsWith(Action, "except:")))
		{
			Value = AfterSplit(Action,":");
			Action = BeforeSplit(Action,":");
			NewTag = "errors:"+Action;
			Value = "errors-condition:"+Value;
			TheReturn.append(Parent);
			TheReturn.append(ContentFor);
			TheReturn.append(Nest.toString());
			TheReturn.append(NewTag);
			TheReturn.append(" ");
			TheReturn.append(Value);
		}
		//class or struct
		else if ((StartsWith(Action, "{")) && (IsIn(Action,"}")))
		{
			Parent = "";
			TheDataType = BeforeSplit(Action,"}");
			TheDataType = AfterSplit(TheDataType,"{");
			Action = AfterSplit(Action,"}");


			if (IsIn(TheDataType,"-"))
			{
				Parent = AfterSplit(TheDataType,"-");
				TheDataType = BeforeSplit(TheDataType,"-");
				if (!TheDataType.equals("template"))
				{
					Action = Action+"-"+Parent;
				}
			}

			if (IsIn(Action,":"))
			{
				Value = AfterSplit(Action,":");
				Action = BeforeSplit(Action,":");
			}

			if (!(Value.equals("")))
			{
				TheReturn.append(TheDataType);
				TheReturn.append(":");
				TheReturn.append(Action);
				TheReturn.append(" params:");
				TheReturn.append(Value);
			}
			else
			{
				TheReturn.append(TheDataType);
				TheReturn.append(":");
				TheReturn.append(Action);
			}
		}

		//method
		else if ((StartsWith(Action, "[")) && (IsIn(Action,"]")))
		{
			TheDataType = BeforeSplit(Action,"]");
			TheDataType = AfterSplit(TheDataType,"[");
			Action = AfterSplit(Action,"]");

			//calling a function
			if (StartsWith(Action, ":"))
			{
				Value = AfterSplit(Action,":");
				Action = TheDataType;

				TheReturn.append(Parent);
				TheReturn.append(ContentFor);
				TheReturn.append(Nest.toString());
				TheReturn.append("stmt:method-");
				TheReturn.append(Action);
				if (!Value.equals(""))
				{
					TheReturn.append(" params:");
					TheReturn.append(Value);
				}
			}
			//is a function
			else
			{
				TheDataType = DataType(TheDataType,false);
				if (IsIn(Action,":"))
				{
					Value = AfterSplit(Action,":");
					Action = BeforeSplit(Action,":");
				}

				if (!(Value.equals("")))
				{
					TheReturn.append(Parent);
					TheReturn.append(ContentFor);
					TheReturn.append(Nest.toString());
					TheReturn.append("method:(");
					TheReturn.append(TheDataType);
					TheReturn.append(")");
					TheReturn.append(Action);
					TheReturn.append(" params:");
					TheReturn.append(Value);
				}
				else
				{
					TheReturn.append(Parent);
					TheReturn.append(ContentFor);
					TheReturn.append(Nest.toString());
					TheReturn.append("method:(");
					TheReturn.append(TheDataType);
					TheReturn.append(")");
					TheReturn.append(Action);
				}
			}
		}

		//variables
		else if ((StartsWith(Action, "(")) && (IsIn(Action,")")))
		{
			TheDataType = BeforeSplit(Action,")");
			TheDataType = AfterSplit(TheDataType,"(");
			Action = AfterSplit(Action,")");

			if (StartsWith(TheDataType,"a:"))
			{
				TheDataType = AfterSplit(TheDataType,":");
				TheDataType = TheDataType+":array";
			}
			else if (StartsWith(TheDataType,"v:"))
			{
				TheDataType = AfterSplit(TheDataType,":");
				TheDataType = TheDataType+":vector";
			}

			//replacing data type to represent the variable
			if (StartsWith(Action,":"))
			{
				Action = TheDataType+Action;
				if ((!IsIn(TheDataType,"array")) && (!IsIn(TheDataType,"vector")))
				{
					TheDataType = "";
				}
			}

			if (IsIn(Action,":"))
			{
				Value = AfterSplit(Action,":");
				Action = BeforeSplit(Action,":");
			}

			if (!(Value.equals("")))
			{
				if (StartsWith(Value,"vector:") || StartsWith(Value,"array:"))
				{
					Value = AfterSplit(Value,":");
				}

				if ((!StartsWith(Value,"stmt:")) && (!StartsWith(Value,"[")))
				{
					Value = "stmt:"+Value;
				}

				if (ContentFor.equals("logic-"))
				{
					Value = "+-"+Nest+Value;
				}
				else if (ContentFor.equals("loop-"))
				{
					Value = "o-"+Nest+Value;
				}
				else if (ContentFor.equals("method-"))
				{
					Value = "[]-"+Nest+Value;
				}
				else if (ContentFor.equals("class-"))
				{
					Value = "{}-"+Nest+Value;
				}

				if ((!EndsWith(TheDataType,":vector")) && (!EndsWith(TheDataType,":array")))
				{
					//translate value, if needed
					Value = TranslateTag(Value);
				}

				if (StartsWith(Value,"\""))
				{
					Value = "stmt:"+Value;
				}

				if (StartsWith(Value,"vector:") || StartsWith(Value,"array:"))
				{
					TheReturn.append(Parent);
					TheReturn.append(ContentFor);
					TheReturn.append("var:(");
					TheReturn.append(TheDataType);
					TheReturn.append(")");
					TheReturn.append(Action);
					TheReturn.append("= ");
					TheReturn.append(Value);
				}
				else if (EndsWith(TheDataType,":vector") || EndsWith(TheDataType,":array"))
				{
					if ((!StartsWith(Value,"[")) && (!IsIn(Value,"]")))

					{
						Value = AfterSplit(Value,":");
					}

					TheReturn.append(Parent);
					TheReturn.append(ContentFor);
					if ((TheDataType.equals(Action+":vector")) || (TheDataType.equals(Action+":array")))
					{
						TheReturn.append("stmt:<");
					}
					else
					{
						TheReturn.append("var:<");
					}
					TheReturn.append(TheDataType);
					TheReturn.append(">");
					TheReturn.append(Action);
					TheReturn.append(":");
					TheReturn.append(Value);
				}
				else
				{
					TheReturn.append(Parent);
					TheReturn.append(ContentFor);
					TheReturn.append(Nest.toString());
					TheReturn.append("var:(");
					TheReturn.append(TheDataType);
					TheReturn.append(")");
					TheReturn.append(Action);
					TheReturn.append("= ");
					TheReturn.append(Value);
				}

			}
			else
			{
				TheReturn.append(Parent);
				TheReturn.append(ContentFor);
				TheReturn.append(Nest.toString());
				if (EndsWith(TheDataType,":vector"))
				{
					TheReturn.append("var:<");
					TheReturn.append(TheDataType);
//					TheReturn.append(">:");
					TheReturn.append(">");
				}
				else
				{
					TheReturn.append("var:(");
					TheReturn.append(TheDataType);
					TheReturn.append(")");
				}
				TheReturn.append(Action);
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
		else if ((StartsWith(Action, "<")) && (IsIn(Action,">")) && (!StartsWith(Action, "<<")) && (!StartsWith(Action, "<-")))
		{
			String VectorOrArray = "";
			TheDataType = BeforeSplit(Action,">");
			TheDataType = AfterSplit(TheDataType,"<");
			Action = AfterSplit(Action,">");

			//replacing data type to represent the variable
			if (StartsWith(Action,":"))
			{
				Action = TheDataType+Action;
				TheDataType = "";
			}

			if (IsIn(Action,":"))
			{
				Value = AfterSplit(Action,":");
				Action = BeforeSplit(Action,":");

				if ((EndsWith(Action,"]")) && (Value != ""))
				{
					VectorOrArray = "array:";
				}

				if (VectorOrArray == "")
				{
					if (StartsWith(Value,"["))
					{
						VectorOrArray = "vector:";
					}
					else
					{
						VectorOrArray = "array:";
					}
				}
			}

			if (!TheDataType.equals(""))
			{

				if (EndsWith(TheDataType,"]"))
				{
					VectorOrArray = "array:";
				}
				else
				{
					VectorOrArray = "vector:";
				}

				if (!Value.equals(""))
				{
					TheReturn.append(Parent);
					TheReturn.append(ContentFor);
					TheReturn.append("var:<");
					TheReturn.append(VectorOrArray);
					TheReturn.append(TheDataType);
					TheReturn.append(">");
					TheReturn.append(Action);
					TheReturn.append(":");
					TheReturn.append(Value);
				}
				else
				{
					TheReturn.append(Parent);
					TheReturn.append(ContentFor);
					TheReturn.append("var:<");
					TheReturn.append(VectorOrArray);
					TheReturn.append(TheDataType);
					TheReturn.append(">");
					TheReturn.append(Action);
				}
			}
			else
			{
				if (!Value.equals(""))
				{
					TheReturn.append(Parent);
					TheReturn.append(ContentFor);
					TheReturn.append("stmt:<");
					TheReturn.append(VectorOrArray);
					TheReturn.append(TheDataType);
					TheReturn.append(">");
					TheReturn.append(Action);
					TheReturn.append(":");
					TheReturn.append(Value);
				}
				else
				{
					TheReturn.append(Parent);
					TheReturn.append(ContentFor);
					TheReturn.append("stmt:<");
					TheReturn.append(VectorOrArray);
					TheReturn.append(TheDataType);
					TheReturn.append(">");
					TheReturn.append(Action);
				}
			}
		}
		else if (Action.equals("el"))
		{
			TheReturn.append(Parent);
			TheReturn.append(ContentFor);
//			TheReturn.append(Nest.toString());
			TheReturn.append("stmt:endline");
		}
		else if (Action.equals("nl"))
		{
			TheReturn.append(Parent);
			TheReturn.append(ContentFor);
//			TheReturn.append(Nest.toString());
			TheReturn.append("stmt:newline");
		}
		else if (Action.equals("tab"))
		{
			TheReturn.append(Parent);
			TheReturn.append(ContentFor);
//			TheReturn.append(Nest.toString());
			TheReturn.append("stmt:");
			TheReturn.append(Action);
		}
		else
		{
			if (!(Value.equals("")))
			{
				TheReturn.append(Parent);
				TheReturn.append(ContentFor);
				TheReturn.append(Nest.toString());
				TheReturn.append(Action);
				TheReturn.append(":");
				TheReturn.append(Value);
			}
			else
			{
				TheReturn.append(Parent);
				TheReturn.append(ContentFor);
				TheReturn.append(Nest.toString());
				TheReturn.append(Action);
			}
		}

		//layer 2 debugging
		if (Debug2)
		{
			print(TagName+"[return]:>>");
			print(TagName+"\t{");
			print(TheReturn.toString());
			print(TagName+"\t}");
		}

		return TheReturn.toString();
	}

	public static String HandleTabs(String CalledBy, String Tabs, String Content)
	{
		StringBuilder AutoTabs = new StringBuilder("");

		if ((!Content.equals("stmt:endline")) && (!Content.equals("stmt:newline")))
		{
			if (StartsWith(Content,"stmt:") || StartsWith(Content,"var:"))
			{
				int lp = 0;
				int end = Tabs.length();

				if ((CalledBy.equals("method")) && (end == 1))
				{
					end = 2;
				}

				while (lp != end)
				{
					AutoTabs.append("stmt:tab ");
					lp++;
				}
			}
		}

		return AutoTabs.toString();
	}

	public static String DataType(String Type, boolean getNull)
	{
		//handle strings
		if (((Type.equals("String")) || (Type.equals("string")) || (Type.equals("std::string"))) && (getNull == false))
		{
			return "String";
		}
		else if (((Type.equals("String")) || (Type.equals("string")) || (Type.equals("std::string"))) && (getNull == true))
		{
			return "\"\"";
		}
		else if (((Type.equals("auto")) || (Type.equals("Object"))) && (getNull == false))
		{
			return "Object";
		}
		else if (((Type.equals("boolean")) || (Type.equals("bool"))) && (getNull == false))
		{
			return "boolean";
		}
		else if (((Type.equals("boolean")) || (Type.equals("bool"))) && (getNull == true))
		{
			return "false";
		}
		else if ((Type.equals("false")) || (Type.equals("False")))
		{
			return "false";
		}
		else if ((Type.equals("true")) || (Type.equals("True")))
		{
			return "true";
		}
		else
		{
			if (getNull == false)
			{
				return Type;
			}
			else
			{
				return "";
			}
		}
	}

	//condition:
	private static String Conditions(String input)
	{

		String TagName = "conditions";
		//layer 1 debugging
		if (Debug1)
		{
			print(TagName+"[input]:> "+input);
		}

		String Condit = AfterSplit(input,":");
		Condit = CharTranslateTo(Condit);

		if (IsIn(Condit," "))
		{
			String[] Conditions = split(Condit," ");
			int lp = 0;
			int end = len(Conditions);
			String Keep = "";
			while (lp != end)
			{
				Conditions[lp] = TranslateTag(Conditions[lp]);
				Keep = Conditions[lp];
				Conditions[lp] = GenCode("",Conditions[lp]);
				if (Conditions[lp].equals(""))
				{
					Conditions[lp] = Keep;
				}
				lp++;
			}
			Condit = join(Conditions, " ");
		}
		else
		{
			Condit = DataType(Condit,false);
			String OldCondit = Condit;
			Condit = TranslateTag(Condit);
			Condit = GenCode("",Condit);

			if (Condit.equals(""))
			{
				Condit = OldCondit;
			}
		}

		if (IsIn(Condit,"(-not)"))
		{
			Condit = replaceAll(Condit, "\\(-not\\)","!");
		}

		if (IsIn(Condit,"(-or)"))
		{
			Condit = replaceAll(Condit, "\\(-or\\)",") || (");
			Condit = "("+Condit+")";
		}

		if (IsIn(Condit,"(-and)"))
		{
			Condit = replaceAll(Condit, "\\(-and\\)",") && (");
			Condit = "("+Condit+")";
		}

		//convert
		return Condit;
	}

	//params:
	private static String Parameters(String input,String CalledBy)
	{
		String TagName = "params";
		String Params = AfterSplit(input,":");

		//layer 1 debugging
		if (Debug1)
		{
			print(TagName+"[Tag]:> "+Params);
			print(TagName+"[Called by]:> "+CalledBy);
		}

		if ((CalledBy.equals("class")) || (CalledBy.equals("method")) || (CalledBy.equals("stmt")))
		{
			if (Params.equals("cli"))
			{
				Params = "String[] args";
			}
			//param-type,param-type,param-type
			if ((StartsWith(Params,"(")) && (IsIn(Params,")")) && (IsIn(Params,",")))
			{
				String Name = BeforeSplit(Params,",");
				String more = AfterSplit(Params,",");
				String Type = BeforeSplit(Name,")");

				Name = AfterSplit(Name,")");
				Type = AfterSplit(Type,"(");
				Type = DataType(Type,false);
				more = Parameters("params:"+more,CalledBy);

				if (Name.equals(""))
				{
					Params = Type+", "+more;
				}
				else
				{
					Params = Type+" "+Name+", "+more;
				}
			}
			//param-type
			else if ((StartsWith(Params,"(")) && (IsIn(Params,")")))
			{
				String Name = AfterSplit(Params,")");
				String Type = BeforeSplit(Params,")");

				Type = AfterSplit(Type,"(");
				Type = DataType(Type,false);
				Params = Type+" "+Name;
				if (Name.equals(""))
				{
					Params = Type;
				}
			}
		}

		//layer 2 debugging
		if (Debug2)
		{
			print(TagName+"[return]:>>");
			print(TagName+"\t{");
			print(Params);
			print(TagName+"\t}");
		}

		return Params;
	}

	private static String Class(String TheName, String Content)
	{

		String TagName = "class";

		StringBuilder Complete = new StringBuilder("");
		StringBuilder FinalVars = new StringBuilder("");
		StringBuilder PrivateVars = new StringBuilder("");
		StringBuilder PublicVars = new StringBuilder("");
		String VarContent = "";
		String Constructor = "";
		StringBuilder ConstContent = new StringBuilder("");
		String ParentClass = "";
		String Process = "";
		String Params = "";
		StringBuilder ClassContent = new StringBuilder("");

		TheName = AfterSplit(TheName,":");

		//layer 1 debugging
		if (Debug1)
		{
			print(TagName+"[Tag]:> "+TheName);
			print(TagName+"[Content]:> "+Content);
		}

		if (IsIn(TheName,"-"))
		{
			ParentClass = AfterSplit(TheName,"-");
			TheName = BeforeSplit(TheName,"-");
		}

		if ((StartsWith(Content, "params:")) && (Params == ""))
		{
			if (IsIn(Content," "))
			{
				Process = BeforeSplit(Content," ");
				Content = AfterSplit(Content," ");
			}
			else
			{
				Process = Content;
				Content = "";
			}
//			Params = Parameters(Process,"class");
			Params = Process;
		}
		//handle constructor content
		if (StartsWith(Content,"method-"))
		{
			while ((!StartsWith(Content,"class-")) && (Content != ""))
			{
				String Item = "";
				if (IsIn(Content," "))
				{
					Item = BeforeSplit(Content," ");
					Content = AfterSplit(Content," ");
				}
				else
				{
					Item = Content;
					Content = "";
				}
				ConstContent.append(" ");
				ConstContent.append(Item);
			}
		}

		//class constructor
		if (!Params.equals(""))
		{
			Constructor = GenCode("\t","method:({})"+TheName+" "+Params+ConstContent);
		}
		else
		{
			Constructor = GenCode("\t","method:({})"+TheName+ConstContent);
		}

		if (IsIn(Content," class-"))
		{
			String[] cmds = split(Content," class-");
			int end = len(cmds);
			int lp = 0;
			while (lp != end)
			{
				Content = cmds[lp];
				Content = ReplaceTag(Content, "class-",false);

				if (StartsWith(Content,"method:()"+TheName+" "))
				{
					Content = AfterSplit(Content," ");
					Content = "method:({})"+TheName+" "+Content;
				}
				else if (Content == "method:()"+TheName)
				{
					Content = "method:({})"+TheName;
				}

				if (StartsWith(Content, "method:"))
				{
					ClassContent.append(GenCode("\t",Content));
				}
				else if (StartsWith(Content, "var"))
				{
					if (StartsWith(Content, "var(public)"))
					{
						VarContent = AfterSplit(Content,":");
						VarContent = "stmt:tab var:"+VarContent+" stmt:endline";
						PublicVars.append(GenCode("\t",VarContent));
					}
					else if (StartsWith(Content, "var(private)"))
					{
						VarContent = AfterSplit(Content,":");
						FinalVars.append(GenCode("\t","stmt:tab"));
						FinalVars.append("final ");
						FinalVars.append(GenCode("\t","var:"+VarContent));
						FinalVars.append(GenCode("\t","stmt:endline"));
					}
					else if (StartsWith(Content, "var(protected)"))
					{
						VarContent = AfterSplit(Content,":");
						PrivateVars.append(GenCode("\t","stmt:tab"));
						PrivateVars.append("private ");
						PrivateVars.append(GenCode("\t","var:"+VarContent));
						PrivateVars.append(GenCode("\t","stmt:endline"));
					}
					else
					{
						ClassContent.append(GenCode("\t",Content));
					}
				}
				else
				{
					ClassContent.append(GenCode("\t",Content));
				}

				lp++;
			}
		}
		else if (IsIn(Content," method:"))
		{
			String[] cmds = split(Content," method:");
			int end = len(cmds);
			int lp = 0;
			while (lp != end)
			{
				if (StartsWith(cmds[lp], "method:"))
				{
					ClassContent.append(GenCode("\t",cmds[lp]));
				}
				else
				{
					ClassContent.append(GenCode("\t","method:"+cmds[lp]));
				}
				lp++;
			}
		}
		else
		{
			Content = ReplaceTag(Content, "class-",false);
			if (StartsWith(Content,"method:()"+TheName))
			{
				Content = AfterSplit(Content,")");
				Content = "method:({})"+Content;
			}
			ClassContent.append(GenCode("\t",Content));
		}

		Complete.append("class ");
		Complete.append(TheName);
		//handle parent class
		if (!ParentClass.equals(""))
		{
			Complete.append(" extends ");
			Complete.append(ParentClass);
		}
		Complete.append(" {\n");
		if (!FinalVars.toString().equals(""))
		{
			Complete.append("\n\t//Protected Variables\n");
			Complete.append(FinalVars.toString());
		}
		if (!PrivateVars.toString().equals(""))
		{
			Complete.append("\n\t//Private Variables\n");
			Complete.append(PrivateVars.toString());
		}
		if (!PublicVars.toString().equals(""))
		{
			Complete.append("\n\t//Public Variables\n");
			Complete.append(PublicVars.toString());
		}
		if (!Constructor.equals(""))
		{
			Complete.append("\n\t//class constructor\n");
			Complete.append(Constructor);
			Complete.append("\n");
		}
		Complete.append(ClassContent);
		Complete.append("}\n");

		//layer 2 debugging
		if (Debug2)
		{
			print(TagName+"[return]:>>");
			print(TagName+"\t{");
			print(Complete);
			print(TagName+"\t}");
		}

		return Complete.toString();
	}

	//method:
	private static String Method(String Tabs, String Name, String Content)
	{

		String TagName = "method";

		boolean Last = false;
		boolean CanSplit = true;
		boolean AssignDefault = false;
		String ReturnVar = "TheReturn";
		String DefaultValue = "";
		StringBuilder Complete = new StringBuilder("");
		Name = AfterSplit(Name,":");
		String AutoTabs = "";

		String PublicOrPrivate = "public";

		if ((IsIn(Name,"method(")) && (IsIn(Name,"):")))
		{
			PublicOrPrivate = AfterSplit(Name,"method");
			PublicOrPrivate = BeforeSplit(PublicOrPrivate,":");
			PublicOrPrivate = PublicOrPrivate.substring(1, PublicOrPrivate.length()-1);
		}

		String TheName = "";
		String OldType = "";
		String Type = "";
		String Params = "";
		StringBuilder MethodContent = new StringBuilder("");
		StringBuilder OtherContent = new StringBuilder("");
		StringBuilder NewContent = new StringBuilder("");
		String Process = "";

		//method:(<type>)<name>
		if ((StartsWith(Name,"(")) && (IsIn(Name,")")))
		{
			Type = BeforeSplit(Name,")");
			Type = AfterSplit(Type,"(");
			//get method name
			TheName = AfterSplit(Name,")");
			if (IsIn(Name,"-"))
			{
				ReturnVar = AfterSplit(Type,"-");
				Type = BeforeSplit(Type,"-");
			}

			OldType = Type;

			DefaultValue = DataType(Type,true);

			//Converting data type to correct C++ type
			Type = DataType(Type,false);
		}
		//method:<name>
		else
		{
			//get method name
			TheName = Name;
		}

		//layer 1 debugging
		if (Debug1)
		{
			print(TagName+"[Tag]:> "+TheName);
			print(TagName+"[Content]:> "+Content);
		}


		while (!Content.equals(""))
		{
			//params:
			if ((StartsWith(Content, "params:")) && (Params.equals("")))
			{
				if (IsIn(Content," "))
				{
					Process = BeforeSplit(Content," ");
				}
				else
				{
					Process = Content;
				}
				Params = Parameters(Process,"method");
			}
			//ignore content if calling a "method" or a "class"
			else if ((StartsWith(Content, "method:")) || (StartsWith(Content, "class:")))
			{
				break;
			}
			else
			{
				//handle default return value
				if (StartsWith(Content,"method-var:("))
				{
					String ProcessType = AfterSplit(Content,"(");
					ProcessType = BeforeSplit(ProcessType,")");

					if (StartsWith(Content,"method-var:()"+ReturnVar+"="))
					{
						String OldTag = BeforeSplit(Content,")");
						String OldValue = AfterSplit(Content,")");
						Content = OldTag+Type+")"+OldValue;
						AssignDefault = true;
					}
					else if ((StartsWith(Content,"method-var:("+OldType+")"+ReturnVar+"=")) || (StartsWith(Content,"method-var:("+Type+")"+ReturnVar+"=")) || (StartsWith(Content,"method-var:("+ProcessType+")"+ReturnVar+"=")))
					{
						AssignDefault = true;
					}
				}
				//This is called when a called from the "class" method
				// EX: class:name method:first method:second
				if (IsIn(Content," method:"))
				{
					//Only account for the first method content
					String[] cmds = split(Content," method:");
					Content = cmds[0];
				}

				if ((StartsWith(Content, "method-")) && (IsIn(Content," method-l")))
				{
					String[] all = split(Content," method-l");
					int lp = 0;
					int end = len(all);
					while (lp != end)
					{
						if (lp == 0)
						{

							OtherContent = new StringBuilder(all[lp]);
						}
						else
						{
							if (NewContent.equals(""))
							{
								NewContent = new StringBuilder("method-l");
								NewContent.append(all[lp]);
							}
							else
							{
								NewContent.append(" method-l");
								NewContent.append(all[lp]);
							}
						}
						lp++;
					}
					CanSplit = false;
				}
				else
				{
					OtherContent = new StringBuilder(Content);
					CanSplit = true;
				}

				//layer 2 debugging
				if (Debug2)
				{
					print(TagName+"[OtherContent]:>> "+OtherContent);
					print(TagName+"[NewContent]:>> "+NewContent);
				}

//				OtherContent = ReplaceTag(OtherContent, "method-");

				StringBuilder ParseContent = new StringBuilder("");
				String Corrected = "";

				if (((!(StartsWith(Content.toString(), "method-"))) && (IsIn(Content.toString(), " method-"))) || (StartsWith(Content.toString(), "method-")) && (IsIn(Content.toString(), " method-s")))
//				if (IsIn(OtherContent.toString()," method-"))
				{

					//layer 2 debugging
					if (Debug2)
					{
						print(TagName+"[Content]:>> Does not start with \"method-\" but it contains \"method-\"");
					}

					String[] cmds = split(OtherContent.toString()," method-");
					int end = len(cmds);
					int lp = 0;
					while (lp != end)
					{
						Corrected = ReplaceTag(cmds[lp], "method-",false);

						//layer 2 debugging
						if (Debug2)
						{
							print(TagName+"[Corrected]:>> "+Corrected);
						}

						if (StartsWith(Corrected,"var:") || StartsWith(Corrected,"stmt:"))
						{
							if (ParseContent.toString().equals(""))
							{
								ParseContent = new StringBuilder(Corrected);
							}
							else
							{
								ParseContent.append(" ");
								ParseContent.append(Corrected);
							}

							if ((Corrected.equals("stmt:newline")) || (Corrected.equals("stmt:endline")))
							{
								AutoTabs = HandleTabs("method",Tabs+"\t",ParseContent.toString());

								if (!AutoTabs.equals(""))
								{
									//Generate the loop content
									if (Tabs.equals(""))
									{
										MethodContent.append(GenCode(Tabs+"\t\t",AutoTabs));
									}
									else
									{
										MethodContent.append(GenCode(Tabs+"\t",AutoTabs));
									}
								}
								//process content
								MethodContent.append(GenCode(Tabs+"\t",ParseContent.toString()));
								ParseContent = new StringBuilder("");
							}
						}
						else
						{
							AutoTabs = HandleTabs("method",Tabs+"\t",Corrected);

							if (!AutoTabs.equals(""))
							{
								//Generate the loop content
								if (Tabs.equals(""))
								{
									MethodContent.append(GenCode(Tabs+"\t\t",AutoTabs));
								}
								else
								{
									MethodContent.append(GenCode(Tabs+"\t",AutoTabs));
								}
							}
							//process content
							if (Tabs.equals(""))
							{
								MethodContent.append(GenCode(Tabs+"\t\t",Corrected));
							}
							else
							{
								MethodContent.append(GenCode(Tabs+"\t",Corrected));
							}
						}
						lp++;
					}
				}
				else
				{
					Corrected = ReplaceTag(OtherContent.toString(), "method-",false);

					while (StartsWith(Corrected,"stmt:newline"))
					{
						//Generate the method content
						MethodContent.append(GenCode("",BeforeSplit(Corrected," ")));
						Corrected = AfterSplit(Corrected," ");

						//layer 2 debugging
						if (Debug2)
						{
							print(TagName+"[Corrected]:>> "+Corrected);
						}
					}

					//layer 2 debugging
					if (Debug2)
					{
						print(TagName+"[HandleTabs]:>>");
						print(TagName+"\t{");
						print(Corrected);
						print(TagName+"\t}");
					}


					AutoTabs = HandleTabs("method",Tabs+"\t",Corrected);

					if (!AutoTabs.equals(""))
					{
						//Generate the loop content
						if (Tabs.equals(""))
						{
							MethodContent.append(GenCode(Tabs+"\t\t",AutoTabs));
						}
						else
						{
							MethodContent.append(GenCode(Tabs+"\t",AutoTabs));
						}
					}

					//Generate the loop content
					if (Tabs.equals(""))
					{
						MethodContent.append(GenCode(Tabs+"\t\t",Corrected));
					}
					else
					{
						MethodContent.append(GenCode(Tabs+"\t",Corrected));
					}
				}
				Content = NewContent.toString();

				OtherContent = new StringBuilder("");
				NewContent = new StringBuilder("");
			}
			if (Last)
			{
				break;
			}

			if (IsIn(Content," "))
			{
				if (CanSplit)
				{
					Content = AfterSplit(Content," ");
				}
			}
			else
			{
				Content = "";
				Last = true;
			}
		}


		if (TheName.equals("main"))
		{
			if (!Tabs.equals(""))
			{
				Complete.append(Tabs);
			}
			else
			{
				Complete.append("\t");
			}
			Complete.append("public static void main(");
			Complete.append(Params);
			Complete.append(")\n");
			if (!Tabs.equals(""))
			{
				Complete.append(Tabs);
			}
			else
			{
				Complete.append("\t");
			}
			Complete.append("{\n");

			if (OldType.equals("cli"))
			{
				if (!Tabs.equals(""))
				{
					Complete.append(Tabs);
				}
				Complete.append("\t");
				Complete.append("\t");
				Complete.append("String[] argv = args;");
				Complete.append("\n");
				if (!Tabs.equals(""))
				{
					Complete.append(Tabs);
				}
				Complete.append("\t");
				Complete.append("\t");
				Complete.append("int argc = argv.length;");
				Complete.append("\n");
			}

			Complete.append(MethodContent.toString());
//			Complete.append("\n");
			if (!Tabs.equals(""))
			{
				Complete.append(Tabs);
			}
			else
			{
				Complete.append("\t");
			}
			Complete.append("}\n");
		}
		else
		{

			if ((Type.equals("{}")) || (Type.equals(TheName)))
			{
				if (!Tabs.equals(""))
				{
					Complete.append(Tabs);
				}
				else
				{
					Complete.append("\t");
				}
				Complete.append(PublicOrPrivate);
				Complete.append(" ");
				Complete.append(TheName);
				Complete.append("(");
				Complete.append(Params);
				Complete.append(")\n");
				if (!Tabs.equals(""))
				{
					Complete.append(Tabs);
				}
				else
				{
					Complete.append("\t");
				}
				Complete.append("{\n");
				Complete.append(MethodContent.toString());
//				Complete.append("\n");
				if (!Tabs.equals(""))
				{
					Complete.append(Tabs);
				}
				else
				{
					Complete.append("\t");
				}
				Complete.append("}\n");
			}
			else if ((Type.equals("")) || (Type.equals("void")) || (Type.equals(TheName)))
			{
				if (!Tabs.equals(""))
				{
					Complete.append(Tabs);
				}
				else
				{
					Complete.append("\t");
				}
				Complete.append(PublicOrPrivate);
				Complete.append(" static void ");
				Complete.append(TheName);
				Complete.append("(");
				Complete.append(Params);
				Complete.append(")\n");
				if (!Tabs.equals(""))
				{
					Complete.append(Tabs);
				}
				else
				{
					Complete.append("\t");
				}
				Complete.append("{\n");
				Complete.append(MethodContent.toString());
//				Complete.append("\n");
				if (!Tabs.equals(""))
				{
					Complete.append(Tabs);
				}
				else
				{
					Complete.append("\t");
				}
				Complete.append("}\n");
			}
			else
			{
				if (DefaultValue.equals(""))
				{
					if (!Tabs.equals(""))
					{
						Complete.append(Tabs);
					}
					else
					{
						Complete.append("\t");
					}
					Complete.append(PublicOrPrivate);
					Complete.append(" static ");
					Complete.append(Type);
					Complete.append(" ");
					Complete.append(TheName);
					Complete.append("(");
					Complete.append(Params);
					Complete.append(")\n");
					if (!Tabs.equals(""))
					{
						Complete.append(Tabs);
					}
					else
					{
						Complete.append("\t");
					}
					Complete.append("{\n");
					if (AssignDefault == false)
					{
						if (!Tabs.equals(""))
						{
							Complete.append(Tabs);
							Complete.append("\t");
						}
						else
						{
							Complete.append("\t\t");
						}

						Complete.append(Type);
						Complete.append(" ");
						Complete.append(ReturnVar);
						Complete.append(";\n");
					}

					Complete.append(MethodContent.toString());
					Complete.append("\n");
					if (!Tabs.equals(""))
					{
						Complete.append(Tabs);
						Complete.append("\t");
					}
					else
					{
						Complete.append("\t\t");
					}
					Complete.append("return ");
					Complete.append(ReturnVar);
					Complete.append(";\n");
					if (!Tabs.equals(""))
					{
						Complete.append(Tabs);
					}
					else
					{
						Complete.append("\t");
					}
					Complete.append("}\n");
				}
				else
				{
					if (!Tabs.equals(""))
					{
						Complete.append(Tabs);
					}
					else
					{
						Complete.append("\t");
					}
					Complete.append(PublicOrPrivate);
					Complete.append(" static ");
					Complete.append(Type);
					Complete.append(" ");
					Complete.append(TheName);
					Complete.append("(");
					Complete.append(Params);
					Complete.append(")\n");
					if (!Tabs.equals(""))
					{
						Complete.append(Tabs);
					}
					else
					{
						Complete.append("\t");
					}
					Complete.append("{\n");
					if (AssignDefault == false)
					{
						if (!Tabs.equals(""))
						{
							Complete.append(Tabs);
							Complete.append("\t");
						}
						else
						{
							Complete.append("\t\t");
						}
						Complete.append(Type);
						Complete.append(" ");
						Complete.append(ReturnVar);
						Complete.append(" = ");
						Complete.append(DefaultValue);
						Complete.append(";\n");
					}
					Complete.append(MethodContent.toString());
					Complete.append("\n");
					if (!Tabs.equals(""))
					{
						Complete.append(Tabs);
						Complete.append("\t");
					}
					else
					{
						Complete.append("\t\t");
					}
					Complete.append("return ");
					Complete.append(ReturnVar);
					Complete.append(";\n");
					if (!Tabs.equals(""))
					{
						Complete.append(Tabs);
					}
					else
					{
						Complete.append("\t");
					}
					Complete.append("}\n");
				}
			}
		}

		//layer 2 debugging
		if (Debug2)
		{
			print(TagName+"[return]:>>");
			print(TagName+"\t{");
			print(Complete.toString());
			print(TagName+"\t}");
		}

		return Complete.toString();
	}

	//loop:
	private static String Loop(String Tabs, String TheKindType, String Content)
	{
		String TagName = "loop";

		boolean Last = false;
		StringBuilder Complete = new StringBuilder("");
		String RootTag = "";
		String TheCondition = "";
		StringBuilder LoopContent = new StringBuilder("");
		StringBuilder OtherContent = new StringBuilder("");
		StringBuilder NewContent = new StringBuilder("");
		StringBuilder ParentContent = new StringBuilder("");
		String AutoTabs = "";

		//loop:<type>
		if (StartsWith(TheKindType, "loop:"))
		{
			//loop
			TheKindType = AfterSplit(TheKindType,":");
		}

		//layer 1 debugging
		if (Debug1)
		{
			print(TagName+"[Tag]:> "+TheKindType);
			print(TagName+"[Content]:> "+Content);
		}

		//content for loop
		while (!Content.equals(""))
		{
			Content = ReplaceTag(Content, "loop-",false);
//			Content = ReplaceTag(Content, "loop-",true);

			if (StartsWith(Content, "condition"))
			{
				if (IsIn(Content," "))
				{
					TheCondition = BeforeSplit(Content," ");
					Content = AfterSplit(Content," ");
					//Content = ReplaceTag(Content, "loop-",false);
				}
				else
				{
					TheCondition = Content;
				}
				TheCondition = Conditions(TheCondition);
			}

			//nest-<type> <other content>
			//{or}
			//<other content> nest-<type>
			if ((!StartsWith(Content, "nest-")) && (IsIn(Content," nest-")))
			{
				//This section is meant to make sure the recursion is handled correctly
				//The nested loops and logic statements are split accordingly

				//split string wherever a " nest-" is located
				//ALL "nest-" are ignored...notice there is no space before the "nest-"
				String[] all = split(Content," nest-");
				int end = len(all);
				int lp = 0;
				while (lp != end)
				{
					//This content will be processed as content for loop
					if (lp == 0)
					{
						//nest-<type>
						//{or}
						//<other content>
						OtherContent = new StringBuilder(all[lp]);
					}
					//The remaining content is for the next loop
					//nest-<type> <other content> nest-<type> <other content>
					else if (lp == 1)
					{

						NewContent.append("nest-");
						NewContent.append(all[lp]);
					}
					else
					{
						NewContent.append(" nest-");
						NewContent.append(all[lp]);
					}
					lp++;
				}

				AutoTabs = HandleTabs("loop",Tabs+"\t",OtherContent.toString());
				if (!AutoTabs.equals(""))
				{
					LoopContent.append(GenCode(Tabs+"\t",AutoTabs));
					AutoTabs = "";
				}

				//Generate the loop content
				LoopContent.append(GenCode(Tabs+"\t",OtherContent.toString()));
				//The remaning content gets processed
				Content = NewContent.toString();
				//reset old and new content
				OtherContent = new StringBuilder("");
				NewContent = new StringBuilder("");
			}

			//stop recursive loop if the next element is a "method" or a "class"
			if ((StartsWith(Content, "method:")) || (StartsWith(Content, "class:")))
			{
				break;
			}
			//nest-<type>
			else if (StartsWith(Content, "nest-"))
			{
				//"nest-loop" becomes ["nest-", "oop"]
				//{or}
				//"nest-logic" becomes ["nest-", "ogic"]
				RootTag = BeforeSplit(Content,"l");
				//check of " nest-l" is in content
				if (IsIn(Content," "+RootTag+"l"))
				{
					//This section is meant to separate the "nest-loop" from the "nest-logic"
					//loops won't process logic and vise versa

					//split string wherever a " nest-l" is located
					//ALL "nest-l" are ignored...notice there is no space before the "nest-l"
					String[] cmds = split(Content," "+RootTag+"l");
					int end = len(cmds);
					int lp = 0;
					while (lp != end)
					{
						if (lp == 0)
						{
							OtherContent = new StringBuilder(cmds[lp]);
						}
						else
						{
							if (NewContent.toString().equals(""))
							{
								NewContent.append(RootTag);
								NewContent.append("l");
								NewContent.append(cmds[lp]);
							}
							else
							{
								NewContent.append(" ");
								NewContent.append(RootTag);
								NewContent.append("l");
								NewContent.append(cmds[lp]);
							}
						}
						lp++;
					}
				}

				//no " nest-l" found
				else
				{
					OtherContent = new StringBuilder(Content);
				}

				Content = NewContent.toString();

				//"nest-loop" and "nest-nest-loop" becomes "loop"
				while (StartsWith(OtherContent.toString(), "nest-"))
				{
					OtherContent = new StringBuilder(AfterSplit(OtherContent.toString(),"-"));
				}

				//handle the content if the first tag is a stmt: or var:
				if (((StartsWith(OtherContent.toString(), "stmt:") || StartsWith(OtherContent.toString(), "var:")) && IsIn(OtherContent.toString()," ")))
				{
					//examine each tag
					String[] cmds = split(OtherContent.toString()," ");
					OtherContent = new StringBuilder("");
					NewContent = new StringBuilder("");
					int end = len(cmds);
					int lp = 0;
					while (lp != end)
					{
						//as long as the beginning of the tag is stmt:, var:, or params: make sure to build the non-loop/logic tags
						if ((IsIn(cmds[lp],"stmt:") || IsIn(cmds[lp],"var:") || IsIn(cmds[lp],"params:")) && (NewContent.toString().equals("")))
						{
							if (OtherContent.toString().equals(""))
							{
								OtherContent.append(cmds[lp]);
							}
							else
							{
								OtherContent.append(" ");
								OtherContent.append(cmds[lp]);
							}
						}
						//build the rest of the content
						else
						{
							if (NewContent.toString().equals(""))
							{
								NewContent.append(cmds[lp]);
							}
							else
							{
								NewContent.append(" ");
								NewContent.append(cmds[lp]);
							}
						}
						lp++;
					}

					AutoTabs = HandleTabs("loop",Tabs+"\t",OtherContent.toString());
					if (!AutoTabs.equals(""))
					{
						LoopContent.append(GenCode(Tabs+"\t",AutoTabs));
						AutoTabs = "";
					}
					//processes all the statements before a loop/logic
					LoopContent.append(GenCode(Tabs+"\t",OtherContent.toString()));

					//Lets group the nested tages one more time...I am not sure how to avoide this being done again
					if (StartsWith(NewContent.toString(), "nest-"))
					{
						RootTag = BeforeSplit(NewContent.toString(),"l");
						if (IsIn(NewContent.toString()," "+RootTag+"l"))
						{
							//split up the loops and logic accordingly
							cmds = split(NewContent.toString()," "+RootTag+"l");
							NewContent = new StringBuilder("");
							end = len(cmds);
							lp = 0;
							while (lp != end)
							{
								if (lp == 0)
								{
									OtherContent = new StringBuilder(cmds[lp]);
									//remove all nest-
									while (StartsWith(OtherContent.toString(), "nest-"))
									{
										OtherContent = new StringBuilder(AfterSplit(OtherContent.toString(),"-"));
									}

									AutoTabs = HandleTabs("loop",Tabs+"\t",OtherContent.toString());
									if (!AutoTabs.equals(""))
									{
										LoopContent.append(GenCode(Tabs+"\t",AutoTabs));
										AutoTabs = "";
									}
									//process loop/logic
									LoopContent.append(GenCode(Tabs+"\t",OtherContent.toString()));
								}
								else
								{
									if (NewContent.toString().equals(""))
									{
										NewContent.append("l");
										NewContent.append(cmds[lp]);
									}
									else
									{
										NewContent.append(" ");
										NewContent.append(RootTag);
										NewContent.append("l");
										NewContent.append(cmds[lp]);
									}
								}
								lp++;
							}
						}

						while (StartsWith(NewContent.toString(), "nest-"))
						{
							NewContent = new StringBuilder(AfterSplit(NewContent.toString(),"-"));
						}

						AutoTabs = HandleTabs("loop",Tabs+"\t",NewContent.toString());
						if (!AutoTabs.equals(""))
						{
							LoopContent.append(GenCode(Tabs+"\t",AutoTabs));
							AutoTabs = "";
						}

						//process the remaining nest-loop/logic
						LoopContent.append(GenCode(Tabs+"\t",NewContent.toString()));
					}
				}
				//just process as is
				else
				{
					if (IsIn(OtherContent.toString()," parent-"))
					{
						//examine tag
						String[] parent = split(OtherContent.toString()," parent-");
						OtherContent = new StringBuilder("");
						NewContent = new StringBuilder("");
						int pEnd = len(parent);
						int pLp = 0;
						while (pLp != pEnd)
						{
							if ((pLp == 0) || (StartsWith(parent[pLp],"<-")) || (StartsWith(parent[pLp],"<<")))
							{
								if (OtherContent.toString().equals(""))
								{
									OtherContent.append(parent[pLp]);
								}
								else
								{
									OtherContent.append(" ");
									OtherContent.append(TranslateTag(parent[pLp]));
								}
							}
							else
							{
								if (ParentContent.toString().equals(""))
								{
									ParentContent.append(TranslateTag(parent[pLp]));
								}
								else
								{
									ParentContent.append(" ");
									ParentContent.append(TranslateTag(parent[pLp]));
								}
							}
							pLp++;
						}
						ParentContent = new StringBuilder(ReplaceTag(ParentContent.toString(), "loop-",false));
					}
					AutoTabs = HandleTabs("loop",Tabs+"\t",OtherContent.toString());
					if (!AutoTabs.equals(""))
					{
						LoopContent.append(GenCode(Tabs+"\t",AutoTabs));
						AutoTabs = "";
					}
					LoopContent.append(GenCode(Tabs+"\t",OtherContent.toString()));
				}

				//process parent content
				if (!ParentContent.toString().equals(""))
				{
					AutoTabs = HandleTabs("loop",Tabs+"\t",ParentContent.toString());
					if (!AutoTabs.equals(""))
					{
						LoopContent.append(GenCode(Tabs+"\t",AutoTabs));
						AutoTabs = "";
					}
					LoopContent.append(GenCode(Tabs+"\t",ParentContent.toString()));
					ParentContent = new StringBuilder("");
				}

				//clear new content
				NewContent = new StringBuilder("");
			}
			else if ((StartsWith(Content, "var:")) || (StartsWith(Content, "stmt:")))
			{
//				Content = ReplaceTag(Content, "loop-",true);
				AutoTabs = HandleTabs("loop",Tabs+"\t",Content);
				if (!AutoTabs.equals(""))
				{
					LoopContent.append(GenCode(Tabs+"\t",AutoTabs));
					AutoTabs = "";
				}
				LoopContent.append(GenCode(Tabs+"\t",Content));
				Content = "";
			}

			//no nested content
			else
			{
				Content = "";
			}

			//no content left to process
			if (Last)
			{
				break;
			}

			//one last thing to process
			if (!IsIn(Content," "))
			{
				//kill after one more loop
				Last = true;
			}
		}

		//loop:for
		if (TheKindType.equals("for"))
		{
			Complete.append(Tabs);
			Complete.append("for (");
			Complete.append(TheCondition);
			Complete.append(")\n");
			Complete.append(Tabs);
			Complete.append("{\n");
			Complete.append(LoopContent);
			Complete.append(Tabs);
			Complete.append("}\n");
		}
		//loop:do/while
		else if (TheKindType.equals("do-while"))
		{
			Complete.append(Tabs);
			Complete.append("do\n");
			Complete.append(Tabs);
			Complete.append("{\n");
			Complete.append(LoopContent);
			Complete.append(Tabs);
			Complete.append("}\n");
			Complete.append(Tabs);
			Complete.append("while (");
			Complete.append(TheCondition);
			Complete.append(");\n");
		}
		//loop:while
		else
		{
			Complete.append(Tabs);
			Complete.append("while (");
			Complete.append(TheCondition);
			Complete.append(")\n");
			Complete.append(Tabs);
			Complete.append("{\n");
			Complete.append(LoopContent);
			Complete.append(Tabs);
			Complete.append("}\n");
		}

		//layer 2 debugging
		if (Debug2)
		{
			print(TagName+"[return]:>>");
			print(TagName+"\t{");
			print(Complete.toString());
			print(TagName+"\t{");
		}

		return Complete.toString();
	}

	//logic:
	private static String Logic(String Tabs, String TheKindType, String Content)
	{
		String TagName = "logic";

		boolean Last = false;
		StringBuilder Complete = new StringBuilder("");
		String RootTag = "";
		String TheCondition = "";
		StringBuilder LogicContent = new StringBuilder("");
		StringBuilder OtherContent = new StringBuilder("");
		StringBuilder NewContent = new StringBuilder("");
		StringBuilder ParentContent = new StringBuilder("");
		String AutoTabs = "";

		if (StartsWith(TheKindType, "logic:"))
		{
			TheKindType = AfterSplit(TheKindType,":");
		}

		//layer 1 debugging
		if (Debug1)
		{
			print(TagName+"[Tag]:> "+TheKindType);
			print(TagName+"[Content]:> "+Content);
		}

		while (!Content.equals(""))
		{
			Content = ReplaceTag(Content, "logic-",false);
//			Content = ReplaceTag(Content, "logic-",true);

			if (StartsWith(Content, "condition"))
			{
				if (IsIn(Content," "))
				{
					TheCondition = BeforeSplit(Content," ");
					Content = AfterSplit(Content," ");
					//Content = ReplaceTag(Content, "logic-",false);
				}
				else
				{
					TheCondition = Content;
				}
				TheCondition = Conditions(TheCondition);
			}

			//This part of the code is meant to separate the nested content with the current content
			if ((!StartsWith(Content, "nest-")) && (IsIn(Content," nest-")))
			{
				String[] all = split(Content," nest-");
				int end = len(all);
				int lp = 0;
				while (lp != end)
				{
					if (lp == 0)
					{
//						OtherContent.append(all[lp]);
						OtherContent = new StringBuilder(all[lp]);
					}
					else if (lp == 1)
					{
						NewContent.append("nest-");
						NewContent.append(all[lp]);
					}
					else
					{
						NewContent.append(" nest-");
						NewContent.append(all[lp]);
					}
					lp++;
				}

				AutoTabs = HandleTabs("logic",Tabs+"\t",OtherContent.toString());
				if (!AutoTabs.equals(""))
				{
					LogicContent.append(GenCode(Tabs+"\t",AutoTabs));
					AutoTabs = "";
				}
				//Process the current content so as to keep from redoing said content
				LogicContent.append(GenCode(Tabs+"\t",OtherContent.toString()));
				Content = NewContent.toString();
				OtherContent = new StringBuilder("");
				NewContent = new StringBuilder("");
			}

			if ((StartsWith(Content, "method:")) || (StartsWith(Content, "class:")))
			{
				break;
			}

			//This is to handle nested loops and logic
			else if (StartsWith(Content, "nest-"))
			{
				//nest-logic
				// or
				//nest-loop
				RootTag = BeforeSplit(Content,"l");
				if (IsIn(Content," "+RootTag+"l"))
				{
					//split up the loops and logic accordingly
					String[] cmds = split(Content," "+RootTag+"l");
					int end = len(cmds);
					int lp = 0;
					while (lp != end)
					{
						//process now
						if (lp == 0)
						{
							//this tag already contains the nest-logic or nest-loop
							//this will be processed and the following will be ignored for the next recurrsive cycle
							OtherContent = new StringBuilder(cmds[lp]);
						}
						//process later
						else
						{
							//build the next elements
							if (NewContent.equals(""))
							{
								//put back in the nest-l
								NewContent.append(RootTag);
								NewContent.append("l");
								NewContent.append(cmds[lp]);
							}
							else
							{
								//put back in the nest-l and append
								NewContent.append(" ");
								NewContent.append(RootTag);
								NewContent.append("l");
								NewContent.append(cmds[lp]);
							}
						}
						lp++;
					}
				}
				//no need to split nested
				else
				{
					OtherContent = new StringBuilder(Content);
				}

				//the new content will be looped
				Content = NewContent.toString();

				//remove all nest- tags from content
				while (StartsWith(OtherContent.toString(), "nest-"))
				{
					OtherContent = new StringBuilder(AfterSplit(OtherContent.toString(),"-"));
				}

				//handle the content if the first tag is a stmt: or var:
				if (((StartsWith(OtherContent.toString(), "stmt:") || StartsWith(OtherContent.toString(), "var:")) && IsIn(OtherContent.toString()," ")))
				{
					//examine each tag
					String[] cmds = split(OtherContent.toString()," ");
					OtherContent = new StringBuilder("");
					NewContent = new StringBuilder("");
					int end = len(cmds);
					int lp = 0;
					while (lp != end)
					{
						//as long as the beginning of the tag is stmt:, var:, or params: make sure to build the non-loop/logic tags
						if ((IsIn(cmds[lp],"stmt:") || IsIn(cmds[lp],"var:") || IsIn(cmds[lp],"params:")) && (NewContent.toString().equals("")))
						{
							if (OtherContent.toString().equals(""))
							{
								OtherContent = new StringBuilder("");
							}
							else
							{
								OtherContent.append(" ");
								OtherContent.append(cmds[lp]);
							}
						}
						//build the rest of the content
						else
						{
							if (NewContent.toString().equals(""))
							{
								NewContent = new StringBuilder(cmds[lp]);
							}
							else
							{
								NewContent.append(" ");
								NewContent.append(cmds[lp]);
							}
						}
						lp++;
					}

					AutoTabs = HandleTabs("logic",Tabs+"\t",OtherContent.toString());

					if (!AutoTabs.equals(""))
					{
						LogicContent.append(GenCode(Tabs+"\t",AutoTabs));
						AutoTabs = "";
					}

					//processes all the statements before a loop/logic
					LogicContent.append(GenCode(Tabs+"\t",OtherContent.toString()));

					//Lets group the nested tages one more time...I am not sure how to avoide this being done again
					if (StartsWith(NewContent.toString(), "nest-"))
					{
						RootTag = BeforeSplit(NewContent.toString(),"l");
						if (IsIn(NewContent.toString()," "+RootTag+"l"))
						{
							//split up the loops and logic accordingly
							cmds = split(NewContent.toString()," "+RootTag+"l");
							NewContent = new StringBuilder("");
							end = len(cmds);
							lp = 0;
							while (lp != end)
							{
								if (lp == 0)
								{
									OtherContent = new StringBuilder(cmds[lp]);
									//remove all nest-
									while (StartsWith(OtherContent.toString(), "nest-"))
									{
										OtherContent = new StringBuilder(AfterSplit(OtherContent.toString(),"-"));
									}
									//process loop/logic
									LogicContent.append(GenCode(Tabs+"\t",OtherContent.toString()));
								}
								else
								{
									if (NewContent.equals(""))
									{
										NewContent = new StringBuilder(RootTag);
										NewContent.append("l");
										NewContent.append(cmds[lp]);
									}
									else
									{
										NewContent.append(" ");
										NewContent.append(RootTag);
										NewContent.append("l");
										NewContent.append(cmds[lp]);
									}
								}
								lp++;
							}
						}
						//remove all nest-
						while (StartsWith(NewContent.toString(), "nest-"))
						{
							NewContent = new StringBuilder(AfterSplit(NewContent.toString(),"-"));
						}

						AutoTabs = HandleTabs("logic",Tabs+"\t",NewContent.toString());
						if (!AutoTabs.equals(""))
						{
							LogicContent.append(GenCode(Tabs+"\t",AutoTabs));
							AutoTabs = "";
						}
						//process the remaining nest-loop/logic
						LogicContent.append(GenCode(Tabs+"\t",NewContent.toString()));

					}
				}
				//just process as is
				else
				{
					if (IsIn(OtherContent.toString()," parent-"))
					{
						//examine tag
						String[] parent = split(OtherContent.toString()," parent-");
						OtherContent = new StringBuilder("");
						NewContent = new StringBuilder("");
						int pEnd = len(parent);
						int pLp = 0;
						while (pLp != pEnd)
						{
							if ((pLp == 0) || (StartsWith(parent[pLp],"<-")) || (StartsWith(parent[pLp],"<<")))
							{
								if (OtherContent.toString().equals(""))
								{
									OtherContent.append(parent[pLp]);
								}
								else
								{
									OtherContent.append(" ");
									OtherContent.append(TranslateTag(parent[pLp]));
								}
							}
							else
							{
								if (ParentContent.toString().equals(""))
								{
									ParentContent.append(TranslateTag(parent[pLp]));
								}
								else
								{
									ParentContent.append(" ");
									ParentContent.append(TranslateTag(parent[pLp]));
								}
							}
							pLp++;
						}
						ParentContent = new StringBuilder(ReplaceTag(ParentContent.toString(), "logic-",false));
					}

					AutoTabs = HandleTabs("logic",Tabs+"\t",OtherContent.toString());
					if (!AutoTabs.equals(""))
					{
						LogicContent.append(GenCode(Tabs+"\t",AutoTabs));
						AutoTabs = "";
					}
					LogicContent.append(GenCode(Tabs+"\t",OtherContent.toString()));
				}

				//process parent content
				if (!ParentContent.toString().equals(""))
				{
					AutoTabs = HandleTabs("logic",Tabs+"\t",ParentContent.toString());
					if (!AutoTabs.equals(""))
					{
						LogicContent.append(GenCode(Tabs+"\t",AutoTabs));
						AutoTabs = "";
					}
					LogicContent.append(GenCode(Tabs+"\t",ParentContent.toString()));
					ParentContent = new StringBuilder("");
				}

				//clear new content
				NewContent = new StringBuilder("");
			}
			else if ((StartsWith(Content, "var:")) || (StartsWith(Content, "stmt:")))
			{
				AutoTabs = HandleTabs("logic",Tabs+"\t",Content);
				if (!AutoTabs.equals(""))
				{
					LogicContent.append(GenCode(Tabs+"\t",AutoTabs));
					AutoTabs = "";
				}
//				Content = ReplaceTag(Content, "logic-",false);
				LogicContent.append(GenCode(Tabs+"\t",Content));
				Content = "";
			}
			else
			{
				Content = "";
			}

			if (Last)
			{
				break;
			}

			if (!IsIn(Content," "))
			{
				Last = true;
			}
		}

		if (TheKindType.equals("if"))
		{
			Complete.append(Tabs);
			Complete.append("if (");
			Complete.append(TheCondition);
			Complete.append(")\n");
			Complete.append(Tabs);
			Complete.append("{\n");
			Complete.append(LogicContent.toString());
			Complete.append(Tabs);
			Complete.append("}\n");
		}
		else if (TheKindType.equals("else-if"))
		{
			Complete.append(Tabs);
			Complete.append("else if (");
			Complete.append(TheCondition);
			Complete.append(")\n");
			Complete.append(Tabs);
			Complete.append("{\n");
			Complete.append(LogicContent.toString());
			Complete.append(Tabs);
			Complete.append("}\n");
		}
		else if (TheKindType.equals("else"))
		{
			Complete.append(Tabs);
			Complete.append("else\n");
			Complete.append(Tabs);
			Complete.append("{\n");
			Complete.append(LogicContent.toString());
			Complete.append(Tabs);
			Complete.append("}\n");
		}
		else if (TheKindType.equals("case"))
		{
			Complete.append(Tabs);
//			Complete.append("\t");
			Complete.append("case ");
			Complete.append(TheCondition);
			Complete.append(":\n");
//			Complete.append(Tabs);
//			Complete.append("\t");
			Complete.append(LogicContent.toString());
//			Complete.append("\n");
			Complete.append(Tabs);
			Complete.append("\t");
			Complete.append("break;\n");

		}
		else if (TheKindType.equals("default"))
		{
			Complete.append(Tabs);
//			Complete.append("\t");
			Complete.append("default:\n");
//			Complete.append(Tabs);
//			Complete.append("\t");
			Complete.append(LogicContent.toString());
//			Complete.append("\n");
			Complete.append(Tabs);
			Complete.append("\t");
			Complete.append("break;\n");

		}
		else if (TheKindType.equals("switch"))
		{
			Complete.append(Tabs);
//			Complete.append("\t");
			Complete.append("switch (");
			Complete.append(TheCondition);
			Complete.append(")\n");
			Complete.append(Tabs);
//			Complete.append("\t");
			Complete.append("{\n");
			Complete.append(LogicContent.toString());
			Complete.append(Tabs);
//			Complete.append("\t");
			Complete.append("}\n");
		}

		//layer 2 debugging
		if (Debug2)
		{
			print(TagName+"[return]:>>");
			print(TagName+"\t{");
			print(Complete.toString());
			print(TagName+"\t}");
		}

		return Complete.toString();
	}


	//errors:
	private static String Errors(String Tabs, String TheKindType, String Content)
	{
		String TagName = "errors";

		StringBuilder Complete = new StringBuilder("");
		String TheName = "";
		String TheCondition = "";
		String ErrorContent = "";

		if (StartsWith(TheKindType, "errors:"))
		{
			TheKindType = AfterSplit(TheKindType,":");
		}

		TheName = TheKindType;

		//layer 1 debugging
		if (Debug1)
		{
			print(TagName+"[Tag]:> "+TheKindType);
			print(TagName+"[Content]:> "+Content);
		}

		while (!Content.equals(""))
		{
			Content = ReplaceTag(Content, "errors-",false);
//			Content = ReplaceTag(Content, "errors-",true);

			if (StartsWith(Content, "condition"))
			{
				if (IsIn(Content," "))
				{
					TheCondition = BeforeSplit(Content," ");
					Content = AfterSplit(Content," ");
					//Content = ReplaceTag(Content, "logic-",false);
				}
				else
				{
					TheCondition = Content;
				}
				TheCondition = Conditions(TheCondition);
			}

//			ErrorContent = ErrorContent + GenCode(Tabs,Content);

			Content = AfterSplit(Content," ");
		}

		if ((TheName.equals("try")) || (TheName.equals("finally")))
		{
			Complete.append(Tabs);
			Complete.append(TheName);
			Complete.append("\n{\n");
			Complete.append(Tabs);
			Complete.append("\t//content\n");
			if (!ErrorContent.equals(""))
			{
				Complete.append(Tabs);
				Complete.append(ErrorContent);
				Complete.append("\n");
			}
			Complete.append(Tabs);
			Complete.append("}");
		}
		else if ((TheName.equals("catch")) || (TheName.equals("except")))
		{
			Complete.append(Tabs);
			Complete.append("catch (");
			Complete.append(TheCondition);
			Complete.append(" e)\n");
			Complete.append(Tabs);
			Complete.append("{\n");
			Complete.append(Tabs);
			Complete.append("\tcout << \"Error occurred: \" << errorCode;\n");
			if (!ErrorContent.equals(""))
			{
				Complete.append(Tabs);
				Complete.append(ErrorContent);
				Complete.append("\n");
			}
			Complete.append(Tabs);
			Complete.append("}\n");
		}
		else if (TheName.equals("throw"))
		{
			Complete.append(Tabs);
			Complete.append(TheName);
			Complete.append(" new ");
			Complete.append(ErrorContent);
			Complete.append("\n");
		}

		return Complete.toString();
	}

	//stmt:
	private static String Statements(String Tabs, String TheKindType, String Content)
	{
		String TagName = "stmt";

		boolean Last = false;
		StringBuilder Complete = new StringBuilder("");
		StringBuilder StatementContent = new StringBuilder("");
		StringBuilder OtherContent = new StringBuilder("");
		String TheName = "";
		String Name = "";
		String Process = "";
		String Params = "";
		String AutoTabs = "";

		if (StartsWith(TheKindType, "stmt:"))
		{
			TheKindType = AfterSplit(TheKindType,":");
		}

		//layer 1 debugging
		if (Debug1)
		{
			print(TagName+"[Tag]:> "+TheKindType);
			print(TagName+"[Content]:> "+Content);
		}

		if ((!StartsWith(TheKindType, "\"")) && (IsIn(TheKindType,"-")))
		{
			TheName = BeforeSplit(TheKindType,"-");
			Name = AfterSplit(TheKindType,"-");
		}
		else
		{
			TheName = TheKindType;
		}

		while (!Content.equals(""))
		{
			//This handles the parameters of the statements
			if ((StartsWith(Content, "params:")) && (Params == ""))
			{
				if (IsIn(Content," "))
				{
					Process = BeforeSplit(Content," ");
				}
				else
				{
					Process = Content;
				}
				Params = Parameters(Process,"stmt");

				if (IsIn(Params,"(-spc)"))
				{
					Params = replaceAll(Params, "\\(-spc\\)"," ");
				}
			}

			if (Last)
			{
				break;
			}

			while (StartsWith(Content, "nest-"))
			{
				Content = AfterSplit(Content,"-");
			}

			if (!IsIn(Content," "))
			{
				StatementContent.append(GenCode(Tabs,Content));
				Last = true;
			}
			else
			{
				OtherContent = new StringBuilder(BeforeSplit(Content," "));
				Content = AfterSplit(Content," ");
				if (StartsWith(Content, "params:"))
				{
					OtherContent.append(" ");
					OtherContent.append(BeforeSplit(Content," "));
					Content = AfterSplit(Content," ");
				}

				if ((StartsWith(OtherContent.toString(),"loop:") && (!Content.equals(""))) || (StartsWith(OtherContent.toString(),"logic:") && (!Content.equals(""))))
				{
					OtherContent.append(" ");
					OtherContent.append(Content);
					Content = "";
				}
				StatementContent.append(GenCode(Tabs,OtherContent.toString()));

				if (OtherContent.toString().equals("stmt:endline"))
				{
					AutoTabs = HandleTabs("statements",Tabs,Content);
					if (!AutoTabs.equals(""))
					{
						StatementContent.append(GenCode(Tabs,AutoTabs));
						AutoTabs = "";
					}
				}
			}
		}

		//Pull Vector or Array Type
		if ((StartsWith(TheKindType,"<")) && (IsIn(TheKindType,">")))
		{
			String VorA = "";
			String VarType = "";
			String TheValue = "";

			//grab data type
			VarType = BeforeSplit(TheKindType,">");
			VarType = AfterSplit(VarType,"<");
			VarType = BeforeSplit(VarType,":");

			//layer 2 debugging
			if (Debug2)
			{
				print(TagName+"[VarType]:> "+VarType);
			}

			VarType = DataType(VarType,false);

			//vector or array
			VorA = AfterSplit(TheKindType,":");
			VorA = BeforeSplit(VorA,">");

			//name of array
			Name = AfterSplit(TheKindType,">");

			TheName = VorA;
/*
			//name of array
			Name = BeforeSplit(TheKindType,">");
			Name = AfterSplit(Name,"<");
*/

//        	        if (StartsWith(Name,":"))
        	        if (IsIn(Name,":"))
	                {
//				Name = AfterSplit(Name,":");
				TheValue = AfterSplit(Name,":");
				Name = BeforeSplit(Name,":");
				Complete.append(VectAndArray(Name, VarType, VorA, "statement",GenCode("",TranslateTag("stmt:"+TheValue))));
				Complete.append(StatementContent);
			}
			else
			{
				Complete.append(VectAndArray(Name, VarType, VorA, "statement",""));
				Complete.append(StatementContent);
			}
			//pull value
			TheKindType = "";
			TheName = "";
			Name = "";
			VarType = "";
		}
		else if (TheName.equals("method"))
		{
			Complete.append(Name);
			Complete.append("(");
			Complete.append(Params);
			Complete.append(")");
			Complete.append(StatementContent.toString());
		}
		else if (TheName.equals("comment"))
		{
			Complete.append(StatementContent.toString());
			Complete.append(Tabs);
			Complete.append("#Code goes here\n");
		}
		else if (TheName.equals("endline"))
		{
			Complete.append(StatementContent.toString());
			Complete.append(";\n");
		}
		else if (TheName.equals("newline"))
		{
			Complete.append(StatementContent.toString());
			Complete.append("\n");
		}
		else if (TheName.equals("tab"))
		{
			Complete.append("\t");
			Complete.append(StatementContent.toString());
		}
		else
		{
			Complete.append(TheName);
			Complete.append(StatementContent.toString());
		}

		//layer 2 debugging
		if (Debug2)
		{
			print(TagName+"[return]:>>");
			print(TagName+"\t{");
			print(Complete.toString());
			print(TagName+"\t}");
		}

		return Complete.toString();
	}

	//var:
	private static String Variables(String Tabs, String TheKindType, String Content)
	{
		String TagName = "var";

		boolean Last = false;
		boolean MakeEqual = false;
		StringBuilder NewVar = new StringBuilder("");
		String Name = "";
		String VarType = "";
		String Value = "";
		StringBuilder VariableContent = new StringBuilder("");
		StringBuilder OtherContent = new StringBuilder("");
		String AutoTabs = "";

		if (StartsWith(TheKindType, "var:"))
		{
			TheKindType = AfterSplit(TheKindType,":");
		}

		//layer 1 debugging
		if (Debug1)
		{
			print(TagName+"[Tag]:> "+TheKindType);
			print(TagName+"[Content]:> "+Content);
		}

		while (!Content.equals(""))
		{
			//All params are removed

			if (Last)
			{
				break;
			}

			while (StartsWith(Content, "nest-"))
			{
				Content = AfterSplit(Content,"-");
			}

			if (!IsIn(Content," "))
			{
				VariableContent.append(GenCode(Tabs,Content));
				Last = true;
			}
			else
			{
				OtherContent = new StringBuilder(BeforeSplit(Content," "));
				Content = AfterSplit(Content," ");
				if (StartsWith(Content, "params:"))
				{
					OtherContent.append(" ");
					OtherContent.append(BeforeSplit(Content," "));
					Content = AfterSplit(Content," ");
				}

				if ((StartsWith(OtherContent.toString(),"loop:") && (!Content.equals(""))) || (StartsWith(OtherContent.toString(),"logic:") && (!Content.equals(""))))
				{
					OtherContent.append(" ");
					OtherContent.append(Content);
					Content = "";
				}
				VariableContent.append(GenCode(Tabs,OtherContent.toString()));

				if (OtherContent.toString().equals("stmt:endline"))
				{
					AutoTabs = HandleTabs("variables",Tabs,Content);
					if (!AutoTabs.equals(""))
					{
						VariableContent.append(GenCode(Tabs,AutoTabs));
						AutoTabs = "";
					}
				}
			}
		}

		//Pull Variable Type
		if ((StartsWith(TheKindType,"(")) && (IsIn(TheKindType,")")))
		{
			VarType = BeforeSplit(TheKindType,")");
			VarType = AfterSplit(VarType,"(");
			VarType = DataType(VarType,false);
			TheKindType = AfterSplit(TheKindType,")");
			Name = TheKindType;
		}
		//Pull Vector or Array Type
		else if ((StartsWith(TheKindType,"<")) && (IsIn(TheKindType,">")))
		{
			String TheValue = "";
			String VorA = "";
			//grab data type
			VarType = BeforeSplit(TheKindType,">");
			VarType = AfterSplit(VarType,"<");
			VarType = BeforeSplit(VarType,":");

			//layer 2 debugging
			if (Debug2)
			{
				print(TagName+"[VarType]:> "+VarType);
			}

			VarType = DataType(VarType,false);

			//vector or array
			VorA = AfterSplit(TheKindType,":");
			VorA = BeforeSplit(VorA,">");

			//name of array
			Name = AfterSplit(TheKindType,">");

			if (StartsWith(Name,":"))
			{
/*
				TheValue = AfterSplit(Name,":");
				Name = BeforeSplit(Name,":");
*/
				Name = AfterSplit(Name,":");
				NewVar.append(VectAndArray(Name, VarType, VorA, "variable",GenCode("",TranslateTag(TheValue))));
			}
			else if (IsIn(Name,":"))
			{
				TheValue = AfterSplit(Name,":");
				Name = BeforeSplit(Name,":");

//				NewVar.append(VectAndArray(Name, VarType, VorA, "variable",GenCode("",TranslateTag(TheValue))));
				NewVar.append(VectAndArray(Name, VarType, VorA, "variable",TheValue));
			}
			else
			{
				NewVar.append(VectAndArray(Name, VarType, VorA, "variable",""));
			}

			TheKindType = "";
			Name = "";
			VarType = "";
		}
		//Assign Value
		if ((IsIn(TheKindType,"=")) && (!TheKindType.equals("=")))
		{
			MakeEqual = true;
			Name = BeforeSplit(TheKindType,"=");
			Value = AfterSplit(TheKindType,"=");
		}

		if (!VarType.equals(""))
		{
			NewVar.append(VarType);
			NewVar.append(" ");
		}

		if (MakeEqual == true)
		{
			if (IsIn(Value,"(-spc)"))
			{
				Value = replaceAll(Value, "\\(-spc\\)"," ");
			}

			NewVar.append(Name);
			NewVar.append(" = ");
			NewVar.append(Value);
		}
		else
		{
			NewVar.append(Name);
		}
		NewVar.append(VariableContent.toString());

		//layer 2 debugging
		if (Debug2)
		{
			print(TagName+"[return]:>>");
			print(TagName+"\t{");
			print(NewVar.toString());
			print(TagName+"\t}");
		}

		return NewVar.toString();
	}

	private static void Example(String tag)
	{
		print("\t{EXAMPLE}");
		print("Command: "+tag);
//		print("\t---or---");
		int QuoteTotal = 0;
		StringBuilder QuotedMessage = new StringBuilder("");
		String Item = "";
		String Result;
		StringBuilder UserIn = new StringBuilder("");
		if (IsIn(tag," "))
		{
			String[] all = split(tag," ");
			int end = len(all);
			int lp = 0;
			while (lp != end)
			{
				Item = all[lp];
				QuoteTotal += QuoteCount(Item);
				//This all to handle quotes...consider writing this into a function instead of having this all messed around...still works though
				//{
				if (QuoteTotal != 0)
				{
					if (IsEvenNumber(QuoteTotal))
					{
						QuoteTotal = 0;
						if (QuotedMessage.toString().equals(""))
						{
							if (IsIn(Item," "))
							{
								Item = replaceAll(Item," ","(-spc)");
							}
							QuotedMessage.append(Item);
						}
						else
						{
							QuotedMessage.append("(-spc)");
							QuotedMessage.append(Item);
						}

						Item = QuotedMessage.toString();
						if (UserIn.toString().equals(""))
						{
							UserIn.append(TranslateTag(Item));
						}
						else
						{
							UserIn.append(TranslateTag(" "));
							UserIn.append(TranslateTag(Item));
						}
						QuotedMessage = new StringBuilder("");
					}
					else
					{
						if (QuotedMessage.toString().equals(""))
						{
							if (IsIn(Item," "))
							{
								Item = replaceAll(Item," ","(-spc)");
							}
							QuotedMessage.append(Item);
						}
						else
						{
							QuotedMessage.append("(-spc)");
							QuotedMessage.append(Item);
						}
					}
				}
				//}
				else
				{
					if (UserIn.toString().equals(""))
					{
						UserIn.append(TranslateTag(Item));
					}
					else
					{
						UserIn.append(TranslateTag(" "));
						UserIn.append(TranslateTag(Item));
					}
				}

/*
				if (UserIn.toString().equals(""))
				{
					UserIn.append(TranslateTag(all[lp]));
				}
				else
				{
					UserIn.append(" ");
					UserIn.append(TranslateTag(all[lp]));
				}
*/
				lp++;
			}
		}
//		print("Command: "+UserIn);
		print("");
		Result = GenCode("",UserIn.toString());
		Result = CharTranslateTo(Result);
		print("\t{OUTPUT}");
		print(Result);
	}

	private static String GenCode(String Tabs,String GetMe)
	{
		StringBuilder TheCode = new StringBuilder("");
		String[] Args = new String[2];
		if (IsIn(GetMe," "))
		{
			Args[0] = BeforeSplit(GetMe," ");
			Args[1] = AfterSplit(GetMe," ");
		}
		else
		{
			Args[0] = GetMe;
			Args[1] = "";
		}

		if (StartsWith(Args[0], "class:"))
		{
			TheCode.append(Class(Args[0],Args[1]));
		}
		else if (StartsWith(Args[0], "method:"))
		{
			TheCode.append(Method(Tabs,Args[0],Args[1]));
		}
		else if (StartsWith(Args[0], "loop:"))
		{
			TheCode.append(Loop(Tabs,Args[0],Args[1]));
		}
		else if (StartsWith(Args[0], "logic:"))
		{
			TheCode.append(Logic(Tabs, Args[0], Args[1]));
		}
		else if (StartsWith(Args[0], "errors:"))
		{
			TheCode.append(Errors(Tabs, Args[0], Args[1]));
		}
		else if (StartsWith(Args[0], "var:"))
		{
			TheCode.append(Variables(Tabs, Args[0], Args[1]));
		}
		else if (StartsWith(Args[0], "stmt:"))
		{
			TheCode.append(Statements(Tabs, Args[0], Args[1]));
		}
/*
		else if (StartsWith(Args[0], "condition"))
		{
			TheCode.append(Conditions(Args[0]));
		}
		else if (StartsWith(Args[0], "params"))
		{
			TheCode.append(Parameters(Args[0]));
		}
*/
		return TheCode.toString();
	}

	/**
	* @param args the command line arguments
	*/
	public static void main(String[] args)
	{
		int length;
		int numOfArgs = len(args);
		int QuoteTotal = 0;
		StringBuilder QuotedMessage = new StringBuilder("");
		String Item = "";
		String UserIn = "";
		String Content = "";

		if (len(args) == 0)
		{
			banner();
		}
		else
		{
/*
			StringBuilder ArgUserIn = new StringBuilder("");
			for (int lp = 0; lp < numOfArgs; lp++)
			{
				Item = args[lp];
				ArgUserIn.append(TranslateTag(args[0]));
				ArgUserIn.append(" ");
				ArgUserIn.append(TranslateTag(args[lp]));
			}
			UserIn = ArgUserIn.toString();

*/
			StringBuilder ArgUserIn = new StringBuilder("");
			for (int lp = 0; lp < numOfArgs; lp++)
			{
				Item = args[lp];

				//layer 1 debugging
				if (Item.equals("-v"))
				{
					Debug1 = true;
				}
				//layer 2 debugging
				else if (Item.equals("-vv"))
				{
					Debug1 = true;
					Debug2 = true;
				}
				//layer 3 debugging
				else if (Item.equals("-vvv"))
				{
					Debug1 = true;
					Debug2 = true;
					Debug3 = true;
				}
				else
				{
					QuoteTotal += QuoteCount(Item);
					//This all to handle quotes...consider writing this into a function instead of having this all messed around...still works though
					//{
					if (QuoteTotal != 0)
					{
						if (IsEvenNumber(QuoteTotal))
						{
							QuoteTotal = 0;
							if (QuotedMessage.toString().equals(""))
							{
								if (IsIn(Item," "))
								{
									Item = replaceAll(Item," ","(-spc)");
								}
								QuotedMessage.append(Item);
							}
							else
							{
								QuotedMessage.append("(-spc)");
								QuotedMessage.append(Item);
							}

							Item = QuotedMessage.toString();
							if (ArgUserIn.toString().equals(""))
							{
								ArgUserIn.append(TranslateTag(Item));
							}
							else
							{
								ArgUserIn.append(TranslateTag(" "));
								ArgUserIn.append(TranslateTag(Item));
							}
							QuotedMessage = new StringBuilder("");
						}
						else
						{
							if (QuotedMessage.toString().equals(""))
							{
								if (IsIn(Item," "))
								{
									Item = replaceAll(Item," ","(-spc)");
								}

								QuotedMessage.append(Item);
							}
							else
							{
								QuotedMessage.append("(-spc)");
								QuotedMessage.append(Item);
							}
						}
					}
					//}
					else
					{
						if (ArgUserIn.toString().equals(""))
						{
							ArgUserIn.append(TranslateTag(Item));
						}
						else
						{
							ArgUserIn.append(TranslateTag(" "));
							ArgUserIn.append(TranslateTag(Item));
						}
					}
				}
				UserIn = ArgUserIn.toString();
			}
		}

		while (true)
		{
			if (len(args) == 0)
			{
				UserIn = raw_input("<<shell>> ");
				if (IsIn(UserIn," "))
				{
					StringBuilder ArgUserIn = new StringBuilder("");
					String[] AllArgs = split(UserIn," ");
					int end = len(AllArgs);
					for (int lp = 0; lp < end; lp++)
					{
						Item = AllArgs[lp];

						//layer 1 debugging
						if (Item.equals("-v"))
						{
							Debug1 = true;
						}
						//layer 2 debugging
						else if (Item.equals("-vv"))
						{
							Debug1 = true;
							Debug2 = true;
						}
						//layer 3 debugging
						else if (Item.equals("-vvv"))
						{
							Debug1 = true;
							Debug2 = true;
							Debug3 = true;
						}
						else
						{
							QuoteTotal += QuoteCount(Item);
							//This all to handle quotes...consider writing this into a function instead of having this all messed around...still works though
							//{
							if (QuoteTotal != 0)
							{
								if (IsEvenNumber(QuoteTotal))
								{
									QuoteTotal = 0;
									if (QuotedMessage.toString().equals(""))
									{
										if (IsIn(Item," "))
										{
											Item = replaceAll(Item," ","(-spc)");
										}
										QuotedMessage.append(Item);
									}
									else
									{
										QuotedMessage.append("(-spc)");
										QuotedMessage.append(Item);
									}

									Item = QuotedMessage.toString();
									if (ArgUserIn.toString().equals(""))
									{
										ArgUserIn.append(TranslateTag(Item));
									}
									else
									{
										ArgUserIn.append(TranslateTag(" "));
										ArgUserIn.append(TranslateTag(Item));
									}
									QuotedMessage = new StringBuilder("");
								}
								else
								{
									if (QuotedMessage.toString().equals(""))
									{
										if (IsIn(Item," "))
										{
											Item = replaceAll(Item," ","(-spc)");
										}
										QuotedMessage.append(Item);
									}
									else
									{
										QuotedMessage.append("(-spc)");
										QuotedMessage.append(Item);
									}
								}
							}
							//}
							else
							{
								if (ArgUserIn.toString().equals(""))
								{
									ArgUserIn.append(TranslateTag(Item));
								}
								else
								{
									ArgUserIn.append(TranslateTag(" "));
									ArgUserIn.append(TranslateTag(Item));
								}
							}
						}
					}
					UserIn = ArgUserIn.toString();
				}

				UserIn = TranslateTag(UserIn);
			}

			if (UserIn.equals("exit"))
			{
				break;
			}
/*
			else if (UserIn.equals("clear"))
			{
				clear();
			}
*/
			else if (((UserIn.equals("--version")) && (len(args) >= 1)) || ((UserIn.equals("version")) && (len(args) == 0)))
			{
				print(Version);
			}
			else if (StartsWith(UserIn, "help"))
			{
				Help(UserIn);
			}
			else
			{
				Content = GenCode("",UserIn);
				if (!Content.equals(""))
				{
					Content = CharTranslateTo(Content);
					print(Content);
				}
			}

			if (len(args) >= 1)
			{
				break;
			}
		}
	}
}
