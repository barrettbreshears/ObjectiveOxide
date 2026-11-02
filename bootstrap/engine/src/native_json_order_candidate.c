static void json_order(Json *j){
 if(j->kind!=8||!j->head)return;
 unsigned e=j->head;for(;json_entries[e].next;e=json_entries[e].next){tick();if(compare(json_entries[e].key,json_entries[json_entries[e].next].key).number>0)break;}
 if(!json_entries[e].next)return;
 size_t width=1;
 for(;;){unsigned p=j->head,head=0,tail=0;size_t merges=0;
  while(p){tick();++merges;unsigned q=p;size_t left=0,right=width;for(;left<width&&q;++left){tick();q=json_entries[q].next;}
   while(left||(right&&q)){tick();unsigned item;
    if(!left){item=q;q=json_entries[q].next;--right;}
    else if(!right||!q){item=p;p=json_entries[p].next;--left;}
    else if(compare(json_entries[p].key,json_entries[q].key).number<=0){item=p;p=json_entries[p].next;--left;}
    else{item=q;q=json_entries[q].next;--right;}
    if(tail)json_entries[tail].next=item;else head=item;tail=item;
   }p=q;
  }
  if(tail)json_entries[tail].next=0;j->head=head;j->tail=tail;j->recent=0;
  if(merges<=1)return;width*=2;
 }
}
static V json_set(V receiver,V key,V value,int kind){key=string(key);value=json_typed(value,kind);Json *j=json(receiver);if(j->kind!=8)die("JSON setter requires object");V roots[3]={receiver,key,value};Frame q={0};enter(&q,roots);q.arity=3;if(kind==8)roots[2]=value.kind==30?json_scalar_value(value):clone_json(value,2);unsigned found=json_find(j,key);if(found){json_entries[found].value=roots[2];active=q.parent;return val(0,0);}unsigned added=new_json_entry();json_entries[added].key=key;json_entries[added].value=roots[2];if(j->tail)json_entries[j->tail].next=added;else j->head=added;j->tail=added;json_index_add(j,added);j->recent=added;active=q.parent;return val(0,0);}
