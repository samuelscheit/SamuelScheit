## Another email in my inbox

“Phishing emails have been showing up in my inbox for years.” That’s how I described the start of [Phishing Support](https://phishing.support/info) on the project’s About page.

Every time I wanted to report one properly, I had to go through the headers, work out where the message came from, find the hosting provider and send an abuse report.

If the email contained a link to a phishing site, I had to do much of the same work a second time for the website.

I built Phishing Support to automate that process. You can forward an email, upload the original message or submit a link. The service analyzes it, files reports with the relevant providers and keeps a record of their replies.

## One email can be several reports

Imagine an email claiming there’s a problem with a parcel. The delivery company’s name is at the top. There’s a button to pay a small outstanding fee.

If I report the email to the company that carried it, what happens to the page behind the button? Someone who receives the same link over a text message can still open it.

[Phishing Support](https://phishing.support/) treats the message and the linked pages separately. The mail provider can investigate the message. The hosting company can act on the page. The registrar has a different relationship to the domain. Each needs enough evidence to identify the part they can do something about.

The distinction matters when a legitimate service is used to host a malicious page. In that case the report needs to identify the particular page or account involved. Reporting the entire service would implicate thousands of unrelated users.

## Did the provider receive it?

Now imagine you submit the report. The provider creates a ticket. Before the confirmation reaches you, the connection drops.

Do you click Submit again?

A person might check their inbox for a receipt first. A background job that only knows “succeeded” and “failed” is likely to try again. A few restarts later the abuse desk could have a stack of identical tickets.

For provider forms the worker records that it has started the attempt before it touches the form. If it gets interrupted at the wrong moment, the next worker can see that the outcome is uncertain. That gives us a chance to check what happened before sending anything else.

The same applies across providers. A confirmed report at one company stays confirmed while another company’s contact form is down. On the case page I can go back to each submission, see what went out and read the replies.

## How long did the page stay up?

An automatic acknowledgement can arrive in seconds. The phishing page might still be up tomorrow.

The [provider statistics](https://phishing.support/providers) separate acknowledgements, rejections and reports of action. They also show how often sites went down and how long it took.

Those figures need context. A report that never reached the provider doesn’t count against its response rate. And if three companies received the same report and the page disappeared, that alone can’t establish which one took it down. Sometimes a page simply goes away on its own.

For someone reviewing the case, the useful distinction is between three events. The provider received the report. The provider says it acted. The page has stopped loading. They can happen hours apart, and sometimes there’s only evidence for one of them.

## Reporting a message

Forward a message to [report@phishing.support](mailto:report@phishing.support) or upload an email file through the website. A link can also be submitted by itself.

If you try the [public service](https://phishing.support/), only submit material you’re allowed to share publicly. You can also [read the source](https://github.com/samuelscheit/phishing.support) to see how reporting works.
